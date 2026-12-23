import sqlite3
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import app.database as db


_REAL_CONNECT = sqlite3.connect


class TrackedConnection(sqlite3.Connection):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.commit_calls = 0
        self.rollback_calls = 0
        self.was_closed = False

    def commit(self):
        self.commit_calls += 1
        return super().commit()

    def rollback(self):
        self.rollback_calls += 1
        return super().rollback()

    def close(self):
        self.was_closed = True
        return super().close()


class TestConnectionLifecycle(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.original_path = db.DB_PATH
        db.DB_PATH = Path(self.tmp.name) / "lifecycle.sqlite"
        conn = _REAL_CONNECT(db.DB_PATH)
        conn.execute("CREATE TABLE records (id INTEGER PRIMARY KEY, value TEXT NOT NULL)")
        conn.execute("CREATE TABLE parent (id INTEGER PRIMARY KEY)")
        conn.execute("CREATE TABLE child (parent_id INTEGER REFERENCES parent(id))")
        conn.commit()
        conn.close()
        self.connections = []

    def tearDown(self):
        db.DB_PATH = self.original_path
        self.tmp.cleanup()

    def _tracking_connect(self, *args, **kwargs):
        kwargs["factory"] = TrackedConnection
        conn = _REAL_CONNECT(*args, **kwargs)
        self.connections.append(conn)
        return conn

    def _use_tracked_connect(self):
        return patch.object(db.sqlite3, "connect", side_effect=self._tracking_connect)

    def test_success_commits_and_closes(self):
        with self._use_tracked_connect():
            with db.get_connection() as conn:
                conn.execute("INSERT INTO records(value) VALUES ('committed')")
        tracked = self.connections[-1]
        self.assertEqual(tracked.commit_calls, 1)
        self.assertTrue(tracked.was_closed)
        with _REAL_CONNECT(db.DB_PATH) as verify:
            self.assertEqual(verify.execute("SELECT value FROM records").fetchone()[0], "committed")

    def test_exception_rolls_back_and_closes(self):
        with self._use_tracked_connect():
            with self.assertRaisesRegex(RuntimeError, "abort"):
                with db.get_connection() as conn:
                    conn.execute("INSERT INTO records(value) VALUES ('rolled back')")
                    raise RuntimeError("abort")
        tracked = self.connections[-1]
        self.assertEqual(tracked.commit_calls, 0)
        self.assertEqual(tracked.rollback_calls, 1)
        self.assertTrue(tracked.was_closed)
        with _REAL_CONNECT(db.DB_PATH) as verify:
            self.assertEqual(verify.execute("SELECT COUNT(*) FROM records").fetchone()[0], 0)

    def test_foreign_keys_remain_enabled_and_enforced(self):
        with self._use_tracked_connect():
            with self.assertRaises(sqlite3.IntegrityError):
                with db.get_connection() as conn:
                    self.assertEqual(conn.execute("PRAGMA foreign_keys").fetchone()[0], 1)
                    conn.execute("INSERT INTO child(parent_id) VALUES (999)")
        self.assertTrue(self.connections[-1].was_closed)

    def test_readonly_connection_is_closed_and_rejects_writes(self):
        with self._use_tracked_connect():
            with self.assertRaises(sqlite3.OperationalError):
                with db.get_connection(readonly=True) as conn:
                    self.assertEqual(conn.execute("PRAGMA foreign_keys").fetchone()[0], 1)
                    conn.execute("INSERT INTO records(value) VALUES ('not writable')")
        tracked = self.connections[-1]
        self.assertTrue(tracked.was_closed)
        with _REAL_CONNECT(db.DB_PATH) as verify:
            self.assertEqual(verify.execute("SELECT COUNT(*) FROM records").fetchone()[0], 0)

    def test_readonly_success_closes_without_committing(self):
        with self._use_tracked_connect():
            with db.get_connection(readonly=True) as conn:
                conn.execute("SELECT 1").fetchone()
        tracked = self.connections[-1]
        self.assertEqual(tracked.commit_calls, 0)
        self.assertTrue(tracked.was_closed)


if __name__ == "__main__":
    unittest.main()
