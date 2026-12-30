import asyncio
import tempfile
import unittest
from pathlib import Path

from fastapi import HTTPException
from fastapi.testclient import TestClient
from pydantic import ValidationError

import app.database as db
from app.main import app
from app.models.governance import (
    ClassificationUpdate,
    DatasetColumnUpdate,
    DatasetMetadataUpdate,
    DatasetTagCreate,
)
from app.services.governance_service import (
    add_dataset_tag,
    delete_dataset_tag,
    get_dataset_metadata,
    list_dataset_columns,
    list_dataset_tags,
    set_column_classification,
    set_dataset_classification,
    update_dataset_column,
    update_dataset_metadata,
)
from app.services.upload_service import import_csv_to_sqlite


class UploadStub:
    filename = "customers.csv"

    async def read(self):
        return b"id,email\n1,ana@example.test\n2,leo@example.test\n"


class GovernanceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.old_db_path = db.DB_PATH
        db.DB_PATH = Path(self.temp.name) / "governance.sqlite"
        db.init_db()
        with db.get_connection() as conn:
            conn.execute('CREATE TABLE "customers" (id INTEGER, email TEXT)')
            cursor = conn.execute(
                "INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES(?,?,?)",
                ("gold", "customers", 0),
            )
            self.dataset_id = cursor.lastrowid
            conn.execute("INSERT INTO dataset_metadata(dataset_id) VALUES(?)", (self.dataset_id,))
            conn.executemany(
                """INSERT INTO dataset_columns(dataset_id,column_name,data_type,ordinal_position,nullable)
                   VALUES(?,?,?,?,1)""",
                [(self.dataset_id, "id", "INTEGER", 0), (self.dataset_id, "email", "TEXT", 1)],
            )

    def tearDown(self):
        db.DB_PATH = self.old_db_path
        self.temp.cleanup()

    def test_dataset_metadata_round_trip_and_persistence_after_reopen(self):
        before = get_dataset_metadata("gold", "customers")
        self.assertEqual(before["classification"], "Interno")
        updated = update_dataset_metadata(
            "gold",
            "customers",
            display_name="Customer master",
            description="Clientes de prueba con apóstrofes: 'Ñandú'",
            purpose="Análisis comercial",
            responsible_area="Ventas Perú",
            responsible_contact="data@example.test",
            classification="Confidencial",
            additional_metadata={"owner_note": "café \"azul\"", "retention_days": 365},
        )
        self.assertEqual(updated["classification"], "Confidencial")
        self.assertEqual(updated["name"], "Customer master")
        self.assertEqual(updated["additional_metadata"]["owner_note"], 'café "azul"')
        db.init_db()
        persisted = get_dataset_metadata("gold", "customers")
        self.assertEqual(persisted["description"], "Clientes de prueba con apóstrofes: 'Ñandú'")
        self.assertEqual(persisted["display_name"], "Customer master")
        self.assertEqual(persisted["purpose"], "Análisis comercial")
        self.assertEqual(persisted["additional_metadata"]["retention_days"], 365)

    def test_column_metadata_and_classification(self):
        updated = update_dataset_column(
            "gold",
            "customers",
            "email",
            description="Correo de contacto",
            declared_type="VARCHAR(320)",
            detected_type="text",
            is_sensitive=True,
            classification="Restringido",
        )
        self.assertTrue(updated["is_sensitive"])
        self.assertEqual(updated["classification"], "Restringido")
        self.assertEqual(list_dataset_columns("gold", "customers")["items"][1]["declared_type"], "VARCHAR(320)")
        classified = set_column_classification("gold", "customers", "email", "Confidencial")
        self.assertEqual(classified["classification"], "Confidencial")

    def test_dataset_partial_updates_preserve_omitted_fields_and_clear_explicit_null(self):
        update_dataset_metadata(
            "gold", "customers", description="Ventas mensuales", classification="Confidencial",
            purpose="Análisis comercial", responsible_area="Finanzas",
            responsible_contact="owner@example.test", additional_metadata={"keep": True},
        )
        updated = update_dataset_metadata("gold", "customers", updates={"description": "Ventas trimestrales"})
        self.assertEqual(updated["description"], "Ventas trimestrales")
        self.assertEqual(updated["classification"], "Confidencial")
        self.assertEqual(updated["purpose"], "Análisis comercial")
        self.assertEqual(updated["responsible_area"], "Finanzas")
        self.assertEqual(updated["additional_metadata"], {"keep": True})
        cleared = update_dataset_metadata("gold", "customers", updates={"responsible_area": None})
        self.assertEqual(cleared["responsible_area"], "")
        self.assertEqual(cleared["classification"], "Confidencial")
        changed = update_dataset_metadata("gold", "customers", updates={
            "classification": "Interno", "purpose": "Auditoría", "additional_metadata": {"source": "local"}
        })
        self.assertEqual(changed["purpose"], "Auditoría")
        self.assertEqual(changed["additional_metadata"], {"source": "local"})
        classification_only = update_dataset_metadata(
            "gold", "customers", updates={"classification": "Público"}
        )
        self.assertEqual(classification_only["classification"], "Público")
        self.assertEqual(classification_only["purpose"], "Auditoría")

    def test_column_partial_updates_preserve_omitted_fields(self):
        update_dataset_column(
            "gold", "customers", "email", description="Correo", declared_type="VARCHAR(320)",
            detected_type="email", is_sensitive=True, classification="Restringido",
        )
        updated = update_dataset_column("gold", "customers", "email", updates={"description": "Contacto"})
        self.assertEqual(updated["description"], "Contacto")
        self.assertEqual(updated["declared_type"], "VARCHAR(320)")
        self.assertEqual(updated["detected_type"], "email")
        self.assertTrue(updated["is_sensitive"])
        self.assertEqual(updated["classification"], "Restringido")
        updated = update_dataset_column("gold", "customers", "email", updates={
            "classification": "Confidencial", "is_sensitive": False
        })
        self.assertFalse(updated["is_sensitive"])
        self.assertEqual(updated["description"], "Contacto")
        self.assertEqual(updated["declared_type"], "VARCHAR(320)")

    def test_dataset_classification_and_tags(self):
        classified = set_dataset_classification("gold", "customers", "Público")
        self.assertEqual(classified["classification"], "Público")
        self.assertEqual(add_dataset_tag("gold", "customers", "clientes")["tag"], "clientes")
        with self.assertRaises(HTTPException) as duplicate:
            add_dataset_tag("gold", "customers", "CLIENTES")
        self.assertEqual(duplicate.exception.status_code, 409)
        self.assertEqual(list_dataset_tags("gold", "customers")["items"], ["clientes"])
        delete_dataset_tag("gold", "customers", "Clientes")
        self.assertEqual(list_dataset_tags("gold", "customers")["items"], [])

    def test_tags_normalize_ascii_and_unicode_case_and_are_dataset_scoped(self):
        add_dataset_tag("gold", "customers", "Ética")
        with self.assertRaises(HTTPException) as unicode_duplicate:
            add_dataset_tag("gold", "customers", "e\u0301TICA")
        self.assertEqual(unicode_duplicate.exception.status_code, 409)
        add_dataset_tag("gold", "customers", "Ventas")
        with self.assertRaises(HTTPException) as ascii_duplicate:
            add_dataset_tag("gold", "customers", "VENTAS")
        self.assertEqual(ascii_duplicate.exception.status_code, 409)
        with db.get_connection() as conn:
            cursor = conn.execute(
                "INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES('silver','another',0)"
            )
            other_id = cursor.lastrowid
            conn.execute("INSERT INTO dataset_metadata(dataset_id) VALUES(?)", (other_id,))
            conn.execute('CREATE TABLE "another" (id INTEGER)')
        self.assertEqual(add_dataset_tag("silver", "another", "ventas")["tag"], "ventas")
        delete_dataset_tag("gold", "customers", "ÉTICA")
        self.assertNotIn("Ética", list_dataset_tags("gold", "customers")["items"])

    def test_dataset_delete_cascades_tags(self):
        add_dataset_tag("gold", "customers", "clientes")
        with db.get_connection() as conn:
            conn.execute("DELETE FROM datasets_catalog WHERE id=?", (self.dataset_id,))
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM dataset_tags WHERE dataset_id=?", (self.dataset_id,)).fetchone()[0], 0)

    def test_http_governance_statuses_and_partial_updates(self):
        base = "/api/governance/datasets/gold/customers"
        with TestClient(app) as client:
            first = client.put(base, json={"description": "Ventas", "classification": "Confidencial"})
            self.assertEqual(first.status_code, 200, first.text)
            self.assertEqual(client.get(base).status_code, 200)
            second = client.put(base, json={"description": "Ventas nuevas"})
            self.assertEqual(second.status_code, 200, second.text)
            self.assertEqual(second.json()["classification"], "Confidencial")
            self.assertEqual(client.put(base, json={"classification": "Secreto"}).status_code, 422)
            cleared = client.put(base, json={"responsible_area": None, "additional_metadata": None})
            self.assertEqual(cleared.status_code, 200)
            self.assertEqual(cleared.json()["responsible_area"], "")
            self.assertEqual(cleared.json()["additional_metadata"], {})
            self.assertEqual(client.get("/api/governance/datasets/gold/missing").status_code, 404)
            self.assertEqual(client.put(base + "/columns/missing", json={"description": "x"}).status_code, 404)
            column_url = base + "/columns/email"
            self.assertEqual(client.put(column_url, json={
                "description": "Correo", "declared_type": "VARCHAR(320)", "detected_type": "email",
                "is_sensitive": True, "classification": "Restringido",
            }).status_code, 200)
            column_partial = client.put(column_url, json={"is_sensitive": False, "detected_type": None})
            self.assertEqual(column_partial.status_code, 200)
            self.assertEqual(column_partial.json()["description"], "Correo")
            self.assertEqual(column_partial.json()["declared_type"], "VARCHAR(320)")
            self.assertIsNone(column_partial.json()["detected_type"])
            self.assertEqual(column_partial.json()["classification"], "Restringido")
            self.assertEqual(client.get("/api/governance/datasets/bad-name/customers").status_code, 400)
            self.assertEqual(client.post(base + "/tags", json={"tag": "Ética"}).status_code, 201)
            self.assertEqual(client.post(base + "/tags", json={"tag": "ética"}).status_code, 409)
            self.assertEqual(client.delete(base + "/tags/%C3%A9TICA").status_code, 204)

    def test_replace_drops_removed_column_metadata_and_keeps_retained_column_metadata(self):
        class OneColumnUpload:
            filename = "customers-reduced.csv"

            async def read(self):
                return b"id\n3\n"

        update_dataset_column(
            "gold", "customers", "id", description="Identificador", declared_type="INTEGER",
            detected_type="integer", is_sensitive=False, classification="Interno",
        )
        update_dataset_column(
            "gold", "customers", "email", description="Correo", declared_type="TEXT",
            detected_type="email", is_sensitive=True, classification="Restringido",
        )
        asyncio.run(import_csv_to_sqlite(OneColumnUpload(), "gold", "customers", "replace"))
        columns = list_dataset_columns("gold", "customers")["items"]
        self.assertEqual([column["name"] for column in columns], ["id"])
        self.assertEqual(columns[0]["description"], "Identificador")
        self.assertEqual(columns[0]["classification"], "Interno")

    def test_invalid_classification_and_empty_tag_are_rejected_by_models(self):
        with self.assertRaises(ValidationError):
            ClassificationUpdate(classification="Secreto")
        with self.assertRaises(ValidationError):
            DatasetMetadataUpdate(classification="Privado")
        with self.assertRaises(ValidationError):
            DatasetColumnUpdate(declared_type="   ")
        with self.assertRaises(ValidationError):
            DatasetTagCreate(tag="   ")
        with self.assertRaises(ValidationError):
            DatasetMetadataUpdate(additional_metadata={"not_json": float("nan")})

    def test_missing_dataset_column_and_tag_return_404(self):
        with self.assertRaises(HTTPException) as missing_dataset:
            get_dataset_metadata("gold", "missing")
        self.assertEqual(missing_dataset.exception.status_code, 404)
        with self.assertRaises(HTTPException) as missing_column:
            set_column_classification("gold", "customers", "missing", "Interno")
        self.assertEqual(missing_column.exception.status_code, 404)
        with self.assertRaises(HTTPException) as missing_tag:
            delete_dataset_tag("gold", "customers", "missing")
        self.assertEqual(missing_tag.exception.status_code, 404)

    def test_invalid_provenance_is_returned_without_data_loss(self):
        raw = '{invalid historical ñ json'
        with db.get_connection() as conn:
            conn.execute("UPDATE dataset_metadata SET provenance=? WHERE dataset_id=?", (raw, self.dataset_id))
        result = get_dataset_metadata("gold", "customers")
        self.assertEqual(result["provenance"]["_legacy_raw"], raw)
        update_dataset_metadata(
            "gold", "customers", display_name="", description="updated", purpose="", responsible_area="",
            responsible_contact="", classification="Interno", additional_metadata={},
        )
        with db.get_connection(readonly=True) as conn:
            after = conn.execute("SELECT provenance FROM dataset_metadata WHERE dataset_id=?", (self.dataset_id,)).fetchone()[0]
        self.assertEqual(after, raw)
        self.assertEqual(get_dataset_metadata("gold", "customers")["provenance"]["_legacy_raw"], raw)

    def test_migration_v5_is_registered_and_idempotent(self):
        db.init_db()
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM schema_migrations WHERE version=5").fetchone()[0], 1)
            self.assertEqual(conn.execute("PRAGMA foreign_key_list(dataset_tags)").fetchone()["table"], "datasets_catalog")

    def test_migration_v5_preserves_existing_dataset_metadata(self):
        current_path = db.DB_PATH
        legacy_path = Path(self.temp.name) / "legacy-v4.sqlite"
        try:
            db.DB_PATH = legacy_path
            with db.get_connection() as conn:
                conn.execute("CREATE TABLE schema_migrations(version INTEGER PRIMARY KEY)")
                conn.executemany("INSERT INTO schema_migrations(version) VALUES(?)", [(1,), (2,), (3,), (4,)])
                conn.execute("""CREATE TABLE datasets_catalog(
                    id INTEGER PRIMARY KEY, schema_name TEXT, table_name TEXT UNIQUE,
                    row_count INTEGER DEFAULT 0, created_at TEXT, updated_at TEXT)""")
                conn.execute("""CREATE TABLE dataset_metadata(
                    dataset_id INTEGER PRIMARY KEY, description TEXT NOT NULL DEFAULT '',
                    source_file TEXT, file_size_bytes INTEGER, loaded_at TEXT,
                    provenance TEXT NOT NULL DEFAULT '{}')""")
                conn.execute("""CREATE TABLE dataset_columns(
                    id INTEGER PRIMARY KEY, dataset_id INTEGER, column_name TEXT,
                    data_type TEXT, ordinal_position INTEGER, nullable INTEGER)""")
                conn.execute("INSERT INTO datasets_catalog VALUES(1,'bronze','legacy',2,'created','updated')")
                conn.execute("INSERT INTO dataset_metadata VALUES(1,'legacy description','old.csv',12,'loaded','{\"owner\":\"Equipo\"}')")
            db.init_db()
            with db.get_connection(readonly=True) as conn:
                row = conn.execute("SELECT description,source_file,classification,updated_at FROM dataset_metadata WHERE dataset_id=1").fetchone()
                self.assertEqual(row["description"], "legacy description")
                self.assertEqual(row["source_file"], "old.csv")
                self.assertEqual(row["classification"], "Interno")
                self.assertEqual(row["updated_at"], "updated")
        finally:
            db.DB_PATH = current_path

    def test_governance_routes_are_registered(self):
        paths = app.openapi()["paths"]
        self.assertIn("/api/governance/datasets/{schema_name}/{table_name}", paths)
        self.assertIn("/api/governance/datasets/{schema_name}/{table_name}/columns/{column_name}", paths)
        self.assertIn("/api/governance/datasets/{schema_name}/{table_name}/tags/{tag}", paths)

    def test_csv_append_preserves_column_governance_metadata(self):
        asyncio.run(import_csv_to_sqlite(UploadStub(), "bronze", "csv_customers", "replace"))
        with db.get_connection(readonly=True) as conn:
            dataset_id = conn.execute("SELECT id FROM datasets_catalog WHERE table_name='csv_customers'").fetchone()[0]
        update_dataset_column(
            "bronze", "csv_customers", "email", description="Sensitive contact",
            declared_type="TEXT", detected_type="email", is_sensitive=True,
            classification="Restringido",
        )
        asyncio.run(import_csv_to_sqlite(UploadStub(), "bronze", "csv_customers", "append"))
        email = next(x for x in list_dataset_columns("bronze", "csv_customers")["items"] if x["name"] == "email")
        self.assertTrue(email["is_sensitive"])
        self.assertEqual(email["classification"], "Restringido")
        self.assertEqual(email["description"], "Sensitive contact")
        asyncio.run(import_csv_to_sqlite(UploadStub(), "bronze", "csv_customers", "replace"))
        replaced_email = next(
            item for item in list_dataset_columns("bronze", "csv_customers")["items"]
            if item["name"] == "email"
        )
        self.assertTrue(replaced_email["is_sensitive"])
        self.assertEqual(replaced_email["classification"], "Restringido")
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM dataset_columns WHERE dataset_id=?", (dataset_id,)).fetchone()[0], 2)


if __name__ == "__main__":
    unittest.main()
