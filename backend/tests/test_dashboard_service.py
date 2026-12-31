import tempfile
import unittest
from pathlib import Path

import app.database as db_mod
from app.services.dashboard_service import get_dashboard_summary


class TestDashboardService(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp_dir = tempfile.TemporaryDirectory()
        cls.orig_db_path = db_mod.DB_PATH
        db_mod.DB_PATH = Path(cls.tmp_dir.name) / "test_dash.db"
        db_mod.init_db()

        with db_mod.get_connection(readonly=False) as conn:
            conn.execute(
                "CREATE TABLE ventas (fecha TEXT, categoria TEXT, producto TEXT, cantidad INTEGER, precio_unitario REAL)"
            )
            conn.executemany(
                "INSERT INTO ventas VALUES (?, ?, ?, ?, ?)",
                [
                    ("2026-12-01", "Tech", "Laptop", 2, 1000.0),
                    ("2026-12-01", "Accesorios", "Mouse", 5, 20.0),
                    ("2026-12-02", "Tech", "Monitor", 1, 300.0),
                ],
            )
            conn.execute("CREATE TABLE notas (id INTEGER, texto TEXT)")
            conn.execute("INSERT INTO notas VALUES (1, 'hola')")
            conn.execute(
                "INSERT INTO datasets_catalog (schema_name, table_name, row_count) VALUES ('bronze', 'ventas', 3), ('bronze', 'notas', 1)"
            )
            conn.commit()

    @classmethod
    def tearDownClass(cls):
        db_mod.DB_PATH = cls.orig_db_path
        cls.tmp_dir.cleanup()

    def test_summary_with_sales_columns(self):
        res = get_dashboard_summary("ventas")
        self.assertEqual(res["total_tables"], 2)
        self.assertEqual(res["total_records"], 4)
        self.assertEqual(res["total_sales"], 8.0)
        self.assertEqual(res["total_revenue"], 2400.0)
        self.assertEqual(len(res["sales_by_date"]), 2)
        self.assertEqual(len(res["sales_by_category"]), 2)
        self.assertEqual(res["top_products"][0]["label"], "Mouse")

    def test_summary_without_sales_columns(self):
        res = get_dashboard_summary("notas")
        self.assertEqual(res["analyzed_table"], "notas")
        self.assertIsNone(res["total_sales"])
        self.assertIsNone(res["total_revenue"])
        self.assertEqual(res["sales_by_date"], [])
        self.assertEqual(res["sales_by_category"], [])
        self.assertEqual(res["top_products"], [])


if __name__ == "__main__":
    unittest.main()
