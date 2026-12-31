import sqlite3
import tempfile
import unittest
from pathlib import Path

from fastapi import HTTPException

import app.database as db_mod
from app.services.query_service import (
    execute_readonly_query,
    get_query_history,
    get_query_history_by_id,
)


class TestQueryService(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp_dir = tempfile.TemporaryDirectory()
        cls.orig_db_path = db_mod.DB_PATH
        db_mod.DB_PATH = Path(cls.tmp_dir.name) / "test_teinor.db"
        db_mod.init_db()

        with db_mod.get_connection(readonly=False) as conn:
            conn.execute(
                "CREATE TABLE ventas (id INTEGER, producto TEXT, cantidad INTEGER, precio_unitario REAL)"
            )
            conn.executemany(
                "INSERT INTO ventas VALUES (?, ?, ?, ?)",
                [
                    (1, "Laptop", 2, 1200.0),
                    (2, "Mouse", 5, 25.0),
                    (3, "Laptop", 1, 1200.0),
                    (4, "Teclado", 3, 45.0),
                ],
            )
            conn.commit()

    @classmethod
    def tearDownClass(cls):
        db_mod.DB_PATH = cls.orig_db_path
        cls.tmp_dir.cleanup()

    def test_01_select_simple(self):
        res = execute_readonly_query("SELECT producto, cantidad, precio_unitario FROM ventas;")
        self.assertEqual(res["status"], "Success")
        self.assertEqual(res["row_count"], 4)
        self.assertEqual(res["columns"], ["producto", "cantidad", "precio_unitario"])

    def test_02_select_where(self):
        res = execute_readonly_query("SELECT * FROM ventas WHERE producto = 'Laptop';")
        self.assertEqual(res["row_count"], 2)

    def test_03_select_group_by(self):
        res = execute_readonly_query(
            "SELECT producto, SUM(cantidad) AS total FROM ventas GROUP BY producto;"
        )
        self.assertEqual(res["row_count"], 3)

    def test_04_select_order_by(self):
        res = execute_readonly_query(
            "SELECT producto, precio_unitario FROM ventas ORDER BY precio_unitario DESC;"
        )
        self.assertEqual(res["rows"][0][0], "Laptop")

    def test_05_select_limit(self):
        res = execute_readonly_query("SELECT * FROM ventas LIMIT 2;")
        self.assertEqual(res["row_count"], 2)

    def test_06_cte_readonly(self):
        res = execute_readonly_query(
            "WITH resumen AS (SELECT producto, cantidad FROM ventas) SELECT * FROM resumen LIMIT 3;"
        )
        self.assertEqual(res["status"], "Success")
        self.assertEqual(res["row_count"], 3)

    def test_07_nonexistent_table(self):
        with self.assertRaises(HTTPException) as ctx:
            execute_readonly_query("SELECT * FROM tabla_inexistente;")
        self.assertEqual(ctx.exception.status_code, 400)

    def test_08_syntax_error(self):
        with self.assertRaises(HTTPException) as ctx:
            execute_readonly_query("SELEC * FORM ventas;")
        self.assertEqual(ctx.exception.status_code, 400)

    def test_09_reject_drop_table(self):
        with self.assertRaises(HTTPException) as ctx:
            execute_readonly_query("DROP TABLE ventas;")
        self.assertEqual(ctx.exception.status_code, 400)

    def test_10_reject_delete(self):
        with self.assertRaises(HTTPException) as ctx:
            execute_readonly_query("DELETE FROM ventas WHERE id = 1;")
        self.assertEqual(ctx.exception.status_code, 400)

    def test_11_reject_multiple_statements(self):
        with self.assertRaises(HTTPException) as ctx:
            execute_readonly_query("SELECT * FROM ventas; DROP TABLE ventas;")
        self.assertEqual(ctx.exception.status_code, 400)

    def test_12_history_persistence_and_reuse(self):
        hist = get_query_history(limit=20)
        self.assertGreaterEqual(len(hist["items"]), 6)
        first_id = hist["items"][0]["id"]
        item = get_query_history_by_id(first_id)
        self.assertEqual(item["id"], first_id)


if __name__ == "__main__":
    unittest.main()
