"""Custom Data Quality rule CRUD, evaluation, history and comparison."""

import json
import math
import re
import sqlite3
from typing import Any

from fastapi import HTTPException

from app.database import get_connection
from app.services.data_quality_service import (
    _blank_kind,
    _convertible,
    _date_value,
    _dataset,
    _number,
    _profile_with_connection,
    _quote_identifier,
)


RULE_TYPES = {
    "not_null", "max_null_percentage", "no_empty_strings", "no_whitespace_only", "unique",
    "unique_combination", "allowed_values", "prohibited_values", "regex", "range", "text_length",
    "expected_type",
}
SEVERITY_WEIGHT = {"low": 1, "medium": 2, "high": 3}
EXPECTED_TYPES = {"integer", "numeric", "boolean", "date", "text", "blob"}
SAMPLE_LIMIT = 5
SCORE_METHOD = "worst_severity_adjusted_failure_v1"


def _dataset_columns(conn: sqlite3.Connection, table_name: str) -> dict[str, str]:
    return {row["name"].casefold(): row["name"] for row in conn.execute(
        f"PRAGMA table_info({_quote_identifier(table_name)})"
    ).fetchall()}


def _resolve_column(columns: dict[str, str], name: str | None, *, required: bool = True) -> str | None:
    if name is None:
        if required:
            raise HTTPException(status_code=422, detail="Esta regla requiere column_name.")
        return None
    resolved = columns.get(name.casefold())
    if resolved is None:
        raise HTTPException(status_code=404, detail=f"Columna '{name}' no existe en el dataset.")
    return resolved


def _finite_number(value: Any, name: str) -> float:
    try:
        valid = not isinstance(value, bool) and isinstance(value, (int, float)) and math.isfinite(float(value))
    except (OverflowError, ValueError):
        valid = False
    if not valid:
        raise HTTPException(status_code=422, detail=f"{name} debe ser un número finito.")
    return float(value)


def _validate_parameters(rule_type: str, parameters: dict[str, Any], columns: dict[str, str], column_name: str | None) -> tuple[dict[str, Any], str | None]:
    if rule_type not in RULE_TYPES:
        raise HTTPException(status_code=422, detail="Tipo de regla no permitido.")
    if not isinstance(parameters, dict):
        raise HTTPException(status_code=422, detail="parameters debe ser un objeto JSON.")
    p = dict(parameters)
    if rule_type == "not_null" or rule_type in {"no_empty_strings", "no_whitespace_only", "unique"}:
        if p:
            raise HTTPException(status_code=422, detail=f"La regla {rule_type} no recibe parámetros.")
        resolved = _resolve_column(columns, column_name)
    elif rule_type == "max_null_percentage":
        if set(p) != {"max_percentage"}:
            raise HTTPException(status_code=422, detail="max_null_percentage requiere max_percentage entre 0 y 100.")
        p["max_percentage"] = _finite_number(p["max_percentage"], "max_percentage")
        if not 0 <= p["max_percentage"] <= 100:
            raise HTTPException(status_code=422, detail="max_percentage debe estar entre 0 y 100.")
        resolved = _resolve_column(columns, column_name)
    elif rule_type == "unique_combination":
        if column_name is not None or set(p) != {"columns"} or not isinstance(p["columns"], list) or not 2 <= len(p["columns"]) <= 32 or any(not isinstance(item, str) for item in p["columns"]):
            raise HTTPException(status_code=422, detail="unique_combination requiere de 2 a 32 nombres en parameters.columns y column_name null.")
        names = [_resolve_column(columns, item) for item in p["columns"]]
        if len({name.casefold() for name in names}) != len(names):
            raise HTTPException(status_code=422, detail="La combinación contiene columnas duplicadas.")
        p["columns"] = names
        resolved = None
    elif rule_type in {"allowed_values", "prohibited_values"}:
        if set(p) != {"values"} or not isinstance(p["values"], list) or not 1 <= len(p["values"]) <= 500:
            raise HTTPException(status_code=422, detail=f"{rule_type} requiere entre 1 y 500 valores escalares en parameters.values.")
        if any(value is None or isinstance(value, (list, dict)) or
               (isinstance(value, float) and not math.isfinite(value)) for value in p["values"]):
            raise HTTPException(status_code=422, detail="Los valores deben ser escalares JSON no nulos y finitos.")
        resolved = _resolve_column(columns, column_name)
    elif rule_type == "regex":
        if set(p) != {"pattern"} or not isinstance(p["pattern"], str) or not 1 <= len(p["pattern"]) <= 256:
            raise HTTPException(status_code=422, detail="regex requiere un pattern entre 1 y 256 caracteres.")
        pattern = p["pattern"]
        if re.search(r"\\[1-9]|\(\?[=!<P]", pattern) or re.search(r"\([^)]*(?:[+*]|\{\d*,?\d*\})[^)]*\)[+*{]", pattern) or re.search(r"\([^)]*\|[^)]*\)[+*{]", pattern):
            raise HTTPException(status_code=422, detail="regex usa una construcción no admitida por seguridad.")
        try:
            re.compile(pattern)
        except re.error as exc:
            raise HTTPException(status_code=422, detail=f"Expresión regular inválida: {exc}") from exc
        resolved = _resolve_column(columns, column_name)
    elif rule_type == "range":
        if not p or not set(p) <= {"min", "max"}:
            raise HTTPException(status_code=422, detail="range requiere min, max o ambos.")
        p = {key: _finite_number(value, key) for key, value in p.items()}
        if "min" in p and "max" in p and p["min"] > p["max"]:
            raise HTTPException(status_code=422, detail="min no puede ser mayor que max.")
        resolved = _resolve_column(columns, column_name)
    elif rule_type == "text_length":
        if not p or not set(p) <= {"min", "max"}:
            raise HTTPException(status_code=422, detail="text_length requiere min, max o ambos.")
        for key, value in p.items():
            if isinstance(value, bool) or not isinstance(value, int) or not 0 <= value <= 1_000_000:
                raise HTTPException(status_code=422, detail=f"{key} debe ser un entero entre 0 y 1000000.")
        if "min" in p and "max" in p and p["min"] > p["max"]:
            raise HTTPException(status_code=422, detail="min no puede ser mayor que max.")
        resolved = _resolve_column(columns, column_name)
    elif rule_type == "expected_type":
        if set(p) != {"expected_type"} or not isinstance(p["expected_type"], str) or p["expected_type"] not in EXPECTED_TYPES:
            raise HTTPException(status_code=422, detail=f"expected_type debe ser uno de {sorted(EXPECTED_TYPES)}.")
        resolved = _resolve_column(columns, column_name)
    else:
        raise HTTPException(status_code=422, detail="Tipo de regla no soportado.")
    return p, resolved


def _rule(row: sqlite3.Row) -> dict[str, Any]:
    item = dict(row)
    item["parameters"] = json.loads(item.pop("parameters_json"))
    item["is_active"] = bool(item["is_active"])
    return item


def _get_rule(conn: sqlite3.Connection, dataset_id: int, rule_id: int) -> sqlite3.Row:
    row = conn.execute("SELECT * FROM quality_rules WHERE dataset_id=? AND id=?", (dataset_id, rule_id)).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail="Regla de calidad no encontrada.")
    return row


def create_rule(schema_name: str, table_name: str, payload: dict[str, Any]) -> dict[str, Any]:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        dataset = _dataset(conn, schema_name, table_name)
        columns = _dataset_columns(conn, dataset["table_name"])
        parameters, column_name = _validate_parameters(payload["rule_type"], payload["parameters"], columns, payload.get("column_name"))
        cursor = conn.execute(
            """INSERT INTO quality_rules(dataset_id,column_name,name,description,rule_type,parameters_json,severity,is_active)
               VALUES(?,?,?,?,?,?,?,?)""",
            (dataset["id"], column_name, payload["name"], payload.get("description", ""), payload["rule_type"],
             json.dumps(parameters, ensure_ascii=False, allow_nan=False, separators=(",", ":")),
             payload.get("severity", "medium"), int(payload.get("is_active", True))),
        )
        return _rule(conn.execute("SELECT * FROM quality_rules WHERE id=?", (cursor.lastrowid,)).fetchone())


def list_rules(schema_name: str, table_name: str, *, active: bool | None = None) -> dict[str, Any]:
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        if active is None:
            rows = conn.execute("SELECT * FROM quality_rules WHERE dataset_id=? ORDER BY id", (dataset["id"],)).fetchall()
        else:
            rows = conn.execute("SELECT * FROM quality_rules WHERE dataset_id=? AND is_active=? ORDER BY id", (dataset["id"], int(active))).fetchall()
    return {"items": [_rule(row) for row in rows]}


def get_rule(schema_name: str, table_name: str, rule_id: int) -> dict[str, Any]:
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        return _rule(_get_rule(conn, dataset["id"], rule_id))


def update_rule(schema_name: str, table_name: str, rule_id: int, updates: dict[str, Any]) -> dict[str, Any]:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        dataset = _dataset(conn, schema_name, table_name)
        current = _get_rule(conn, dataset["id"], rule_id)
        merged = {
            "name": current["name"], "description": current["description"], "column_name": current["column_name"],
            "rule_type": current["rule_type"], "parameters": json.loads(current["parameters_json"]),
            "severity": current["severity"], "is_active": bool(current["is_active"]),
        }
        merged.update(updates)
        if "name" in updates and not merged["name"].strip():
            raise HTTPException(status_code=422, detail="El nombre de regla no puede estar vacío.")
        if "description" in updates and merged["description"] is None:
            merged["description"] = ""
        columns = _dataset_columns(conn, dataset["table_name"])
        parameters, column_name = _validate_parameters(merged["rule_type"], merged["parameters"], columns, merged["column_name"])
        conn.execute(
            """UPDATE quality_rules SET column_name=?,name=?,description=?,rule_type=?,parameters_json=?,severity=?,
                      is_active=?,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id=?""",
            (column_name, merged["name"].strip(), merged["description"].strip(), merged["rule_type"],
             json.dumps(parameters, ensure_ascii=False, allow_nan=False, separators=(",", ":")), merged["severity"],
             int(merged["is_active"]), rule_id),
        )
        return _rule(conn.execute("SELECT * FROM quality_rules WHERE id=?", (rule_id,)).fetchone())


def set_rule_active(schema_name: str, table_name: str, rule_id: int, active: bool) -> dict[str, Any]:
    return update_rule(schema_name, table_name, rule_id, {"is_active": active})


def delete_rule(schema_name: str, table_name: str, rule_id: int) -> None:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        dataset = _dataset(conn, schema_name, table_name)
        _get_rule(conn, dataset["id"], rule_id)
        conn.execute("DELETE FROM quality_rules WHERE id=?", (rule_id,))


def _count_and_samples(conn: sqlite3.Connection, table: str, predicate: str, params: tuple[Any, ...], total: int) -> tuple[int, float, list[Any]]:
    table_sql = _quote_identifier(table)
    count = int(conn.execute(f"SELECT COUNT(*) FROM {table_sql} WHERE {predicate}", params).fetchone()[0])
    try:
        sample_rows = conn.execute(f"SELECT rowid FROM {table_sql} WHERE {predicate} LIMIT ?", (*params, SAMPLE_LIMIT)).fetchall()
        samples = [row[0] for row in sample_rows]
    except sqlite3.DatabaseError:
        samples = []
    pct = round(count / total * 100, 2) if total else 0.0
    return count, pct, samples


def _evaluate_one(conn: sqlite3.Connection, table_name: str, row_count: int, rule: sqlite3.Row) -> dict[str, Any]:
    rule_type = rule["rule_type"]
    parameters = json.loads(rule["parameters_json"])
    table_sql = _quote_identifier(table_name)
    column_name = rule["column_name"]
    column = _quote_identifier(column_name) if column_name is not None else None
    count = 0
    percentage = 0.0
    samples: list[Any] = []
    message = "La regla se cumplió."

    if rule_type in {"not_null", "max_null_percentage"}:
        count, percentage, samples = _count_and_samples(conn, table_name, f"{column} IS NULL", (), row_count)
        if rule_type == "max_null_percentage" and percentage <= parameters["max_percentage"]:
            count = 0
            percentage = 0.0
            samples = []
        message = "Se encontraron NULL prohibidos." if rule_type == "not_null" else f"Porcentaje NULL {percentage:.2f}% (máximo {parameters['max_percentage']:.2f}%)."
    elif rule_type == "no_empty_strings":
        count, percentage, samples = _count_and_samples(conn, table_name, f"typeof({column})='text' AND {column}=''", (), row_count)
        message = "Se encontraron cadenas vacías." if count else message
    elif rule_type == "no_whitespace_only":
        count, percentage, samples = _count_and_samples(conn, table_name, f"dq_rule_blank({column})=2", (), row_count)
        message = "Se encontraron cadenas compuestas solo por espacios." if count else message
    elif rule_type == "unique":
        group = f"SELECT {column} FROM {table_sql} WHERE {column} IS NOT NULL GROUP BY {column} HAVING COUNT(*)>1"
        count = int(conn.execute(f"SELECT COALESCE(SUM(n),0) FROM (SELECT COUNT(*) n FROM {table_sql} WHERE {column} IS NOT NULL GROUP BY {column} HAVING COUNT(*)>1)").fetchone()[0])
        percentage = round(count / row_count * 100, 2) if row_count else 0.0
        try:
            samples = [row[0] for row in conn.execute(f"SELECT rowid FROM {table_sql} WHERE {column} IN ({group}) LIMIT ?", (SAMPLE_LIMIT,)).fetchall()]
        except sqlite3.DatabaseError:
            samples = []
        message = "Se encontraron valores duplicados." if count else message
    elif rule_type == "unique_combination":
        names = [_quote_identifier(name) for name in parameters["columns"]]
        group_cols = ",".join(names)
        non_null = " AND ".join(f"{name} IS NOT NULL" for name in names)
        count = int(conn.execute(
            f"SELECT COALESCE(SUM(n),0) FROM (SELECT COUNT(*) n FROM {table_sql} WHERE {non_null} GROUP BY {group_cols} HAVING COUNT(*)>1)"
        ).fetchone()[0])
        percentage = round(count / row_count * 100, 2) if row_count else 0.0
        message = "Se encontraron combinaciones de valores duplicadas." if count else message
        join_conditions = " AND ".join(f"t.{name}=d.{name}" for name in names)
        try:
            samples = [row[0] for row in conn.execute(
                f"SELECT t.rowid FROM {table_sql} AS t JOIN "
                f"(SELECT {group_cols} FROM {table_sql} WHERE {non_null} GROUP BY {group_cols} HAVING COUNT(*)>1) AS d "
                f"ON {join_conditions} LIMIT ?",
                (SAMPLE_LIMIT,),
            ).fetchall()]
        except sqlite3.DatabaseError:
            samples = []
    elif rule_type in {"allowed_values", "prohibited_values"}:
        values = parameters["values"]
        placeholders = ",".join("?" for _ in values)
        operator = "NOT IN" if rule_type == "allowed_values" else "IN"
        predicate = f"{column} IS NOT NULL AND {column} {operator} ({placeholders})"
        count, percentage, samples = _count_and_samples(conn, table_name, predicate, tuple(values), row_count)
        message = "Se encontraron valores fuera de la lista permitida." if rule_type == "allowed_values" else "Se encontraron valores prohibidos."
    elif rule_type == "range":
        clauses = [f"dq_rule_number({column}) IS NULL"]
        params: list[Any] = []
        if "min" in parameters:
            clauses.append(f"dq_rule_number({column}) < ?")
            params.append(parameters["min"])
        if "max" in parameters:
            clauses.append(f"dq_rule_number({column}) > ?")
            params.append(parameters["max"])
        predicate = f"{column} IS NOT NULL AND ({' OR '.join(clauses)})"
        count, percentage, samples = _count_and_samples(conn, table_name, predicate, tuple(params), row_count)
        message = "Se encontraron valores fuera del rango o no numéricos." if count else message
    elif rule_type == "text_length":
        clauses = [f"typeof({column})!='text'"]
        if "min" in parameters:
            clauses.append(f"length({column}) < ?")
        if "max" in parameters:
            clauses.append(f"length({column}) > ?")
        params = [parameters[key] for key in ("min", "max") if key in parameters]
        count, percentage, samples = _count_and_samples(
            conn, table_name, f"{column} IS NOT NULL AND ({' OR '.join(clauses)})", tuple(params), row_count
        )
        message = "Se encontraron textos fuera de la longitud permitida o valores que no son texto." if count else message
    elif rule_type == "expected_type":
        expected = parameters["expected_type"]
        predicate = f"{column} IS NOT NULL AND dq_rule_convertible({column},?)=0"
        count, percentage, samples = _count_and_samples(conn, table_name, predicate, (expected,), row_count)
        message = f"Se encontraron valores incompatibles con el tipo {expected}." if count else message
    elif rule_type == "regex":
        pattern = re.compile(parameters["pattern"])
        count = 0
        try:
            cursor = conn.execute(f"SELECT rowid,{column} FROM {table_sql} WHERE {column} IS NOT NULL")
            has_rowid = True
        except sqlite3.DatabaseError:
            cursor = conn.execute(f"SELECT {column} FROM {table_sql} WHERE {column} IS NOT NULL")
            has_rowid = False
        position = 0
        while batch := cursor.fetchmany(1024):
            for value in batch:
                position += 1
                raw = value[1] if has_rowid else value[0]
                if not isinstance(raw, str) or pattern.fullmatch(raw) is None:
                    count += 1
                    if len(samples) < SAMPLE_LIMIT:
                        samples.append(value[0] if has_rowid else position)
        percentage = round(count / row_count * 100, 2) if row_count else 0.0
        message = "Se encontraron valores que no cumplen la expresión regular." if count else message
    else:
        raise ValueError(f"Unsupported rule type: {rule_type}")

    status = "failed" if count else "passed"
    severity_weight = SEVERITY_WEIGHT[rule["severity"]]
    rule_score = round(100 - percentage * severity_weight / 3, 2) if status == "failed" else 100.0
    return {
        "rule_id": rule["id"], "rule_id_snapshot": rule["id"], "rule_name": rule["name"],
        "rule_type": rule_type, "column_name": column_name, "severity": rule["severity"],
        "parameters": parameters, "status": status, "affected_count": count,
        "total_count": row_count, "failure_percentage": percentage, "rule_score": rule_score,
        "severity_weight": severity_weight, "score_contribution": rule_score,
        "affects_rules_score": True, "message": message,
        "details": {"sample_rowids": samples[:SAMPLE_LIMIT]},
    }


def run_rules(schema_name: str, table_name: str) -> dict[str, Any]:
    results: list[dict[str, Any]] = []
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        table_name_physical = dataset["table_name"]
        conn.create_function("dq_rule_blank", 1, _blank_kind, deterministic=True)
        conn.create_function("dq_rule_number", 1, _number, deterministic=True)
        conn.create_function("dq_rule_convertible", 2, _convertible, deterministic=True)
        conn.create_function("dq_rule_date", 1, _date_value, deterministic=True)
        profile = _profile_with_connection(conn, schema_name, table_name)
        row_count = int(profile["statistics"]["row_count"])
        rules = conn.execute(
            "SELECT * FROM quality_rules WHERE dataset_id=? AND is_active=1 ORDER BY id", (dataset["id"],)
        ).fetchall()
        for rule in rules:
            try:
                current_columns = _dataset_columns(conn, table_name_physical)
                resolved_rule = dict(rule)
                if rule["column_name"] is not None:
                    resolved = current_columns.get(rule["column_name"].casefold())
                    if resolved is None:
                        raise HTTPException(status_code=404, detail=f"La columna configurada '{rule['column_name']}' ya no existe.")
                    resolved_rule["column_name"] = resolved
                params = json.loads(rule["parameters_json"])
                if rule["rule_type"] == "unique_combination":
                    for name in params["columns"]:
                        if name.casefold() not in current_columns:
                            raise HTTPException(status_code=404, detail=f"La columna configurada '{name}' ya no existe.")
                    params["columns"] = [current_columns[name.casefold()] for name in params["columns"]]
                    resolved_rule["parameters_json"] = json.dumps(params, ensure_ascii=False)
                results.append(_evaluate_one(conn, table_name_physical, row_count, resolved_rule))
            except Exception as exc:
                results.append({
                    "rule_id": rule["id"], "rule_id_snapshot": rule["id"], "rule_name": rule["name"],
                    "rule_type": rule["rule_type"], "column_name": rule["column_name"],
                    "severity": rule["severity"], "parameters": json.loads(rule["parameters_json"]),
                    "status": "error", "affected_count": 0, "total_count": row_count,
                    "failure_percentage": None, "rule_score": None,
                    "severity_weight": SEVERITY_WEIGHT[rule["severity"]], "score_contribution": None,
                    "affects_rules_score": False,
                    "message": str(exc.detail) if isinstance(exc, HTTPException) else "Error interno al ejecutar la regla.",
                    "details": {},
                })

    passed = sum(item["status"] == "passed" for item in results)
    failed = sum(item["status"] == "failed" for item in results)
    errors = sum(item["status"] == "error" for item in results)
    evaluated_scores = [item["rule_score"] for item in results if item["rule_score"] is not None]
    rules_score = min(evaluated_scores) if evaluated_scores else None
    profile_score = profile["quality"]["score"]
    combined_score = profile_score if rules_score is None else (rules_score if profile_score is None else min(profile_score, rules_score))
    if not results:
        status = "no_rules"
    elif errors == len(results):
        status = "failed"
    elif errors:
        status = "partial"
    else:
        status = "complete"
    summary = {
        "dataset": profile["dataset"], "rules_total": len(results), "rules_passed": passed,
        "rules_failed": failed, "execution_errors": errors, "execution_status": status,
        "profile_score": profile_score, "rules_score": rules_score, "combined_score": combined_score,
        "score_method": SCORE_METHOD,
        "results": results,
    }
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        current_dataset = conn.execute("SELECT id FROM datasets_catalog WHERE id=?", (dataset["id"],)).fetchone()
        live_rules = {row[0] for row in conn.execute("SELECT id FROM quality_rules WHERE dataset_id=?", (dataset["id"],)).fetchall()} if current_dataset else set()
        cursor = conn.execute(
            """INSERT INTO quality_rule_executions(
                   dataset_id,dataset_schema_name,dataset_table_name,rules_total,rules_passed,rules_failed,
                   execution_errors,execution_status,profile_score,rules_score,combined_score,score_method)
               VALUES(?,?,?,?,?,?,?,?,?,?,?,?)""",
            (dataset["id"] if current_dataset else None, dataset["schema_name"], table_name_physical, len(results),
             passed, failed, errors, status, profile_score, rules_score, combined_score, SCORE_METHOD),
        )
        execution_id = int(cursor.lastrowid)
        executed_at = conn.execute("SELECT executed_at FROM quality_rule_executions WHERE id=?", (execution_id,)).fetchone()[0]
        for item in results:
            conn.execute(
                """INSERT INTO quality_rule_results(
                       execution_id,rule_id,rule_id_snapshot,rule_name,rule_type,column_name,severity,parameters_json,
                       status,affected_count,total_count,failure_percentage,rule_score,message,details_json)
                   VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)""",
                (execution_id, item["rule_id"] if item["rule_id"] in live_rules else None,
                 item["rule_id_snapshot"], item["rule_name"], item["rule_type"], item["column_name"],
                 item["severity"], json.dumps(item["parameters"], ensure_ascii=False, allow_nan=False),
                 item["status"], item["affected_count"], item["total_count"], item["failure_percentage"],
                 item["rule_score"], item["message"], json.dumps(item["details"], ensure_ascii=False, allow_nan=False)),
            )
    summary["execution_id"] = execution_id
    summary["executed_at"] = executed_at
    return summary


def _execution_details(conn: sqlite3.Connection, execution_id: int, dataset_id: int) -> dict[str, Any]:
    run = conn.execute(
        "SELECT * FROM quality_rule_executions WHERE id=? AND dataset_id=?", (execution_id, dataset_id)
    ).fetchone()
    if run is None:
        raise HTTPException(status_code=404, detail="Ejecución de reglas no encontrada.")
    results = conn.execute("SELECT * FROM quality_rule_results WHERE execution_id=? ORDER BY id", (execution_id,)).fetchall()
    return {
        "execution_id": run["id"], "dataset": {"id": run["dataset_id"], "schema_name": run["dataset_schema_name"], "table_name": run["dataset_table_name"]},
        "executed_at": run["executed_at"], "rules_total": run["rules_total"], "rules_passed": run["rules_passed"],
        "rules_failed": run["rules_failed"], "execution_errors": run["execution_errors"],
        "execution_status": run["execution_status"], "profile_score": run["profile_score"],
        "rules_score": run["rules_score"], "combined_score": run["combined_score"],
        "score_method": run["score_method"],
        "results": [{
            "rule_id": row["rule_id_snapshot"], "rule_name": row["rule_name"], "rule_type": row["rule_type"],
            "column_name": row["column_name"], "severity": row["severity"], "parameters": json.loads(row["parameters_json"]),
            "status": row["status"], "affected_count": row["affected_count"], "total_count": row["total_count"],
            "failure_percentage": row["failure_percentage"], "rule_score": row["rule_score"],
            "message": row["message"], "details": json.loads(row["details_json"]),
        } for row in results],
    }


def list_executions(schema_name: str, table_name: str, *, page: int = 1, page_size: int = 50) -> dict[str, Any]:
    if page < 1 or not 1 <= page_size <= 200:
        raise HTTPException(status_code=422, detail="page debe ser >= 1 y page_size debe estar entre 1 y 200.")
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        total = conn.execute("SELECT COUNT(*) FROM quality_rule_executions WHERE dataset_id=?", (dataset["id"],)).fetchone()[0]
        rows = conn.execute(
            "SELECT id,executed_at,rules_total,rules_passed,rules_failed,execution_errors,execution_status,"
            "profile_score,rules_score,combined_score,score_method FROM quality_rule_executions WHERE dataset_id=? "
            "ORDER BY executed_at DESC,id DESC LIMIT ? OFFSET ?",
            (dataset["id"], page_size, (page - 1) * page_size),
        ).fetchall()
    return {"items": [dict(row) for row in rows], "page": page, "page_size": page_size, "total": total}


def get_execution(schema_name: str, table_name: str, execution_id: int) -> dict[str, Any]:
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        return _execution_details(conn, execution_id, dataset["id"])


def rule_history(schema_name: str, table_name: str, rule_id: int, *, page: int = 1, page_size: int = 50) -> dict[str, Any]:
    if page < 1 or not 1 <= page_size <= 200:
        raise HTTPException(status_code=422, detail="page debe ser >= 1 y page_size debe estar entre 1 y 200.")
    with get_connection(readonly=True) as conn:
        dataset = _get_rule_dataset(conn, schema_name, table_name)
        total = conn.execute(
            "SELECT COUNT(*) FROM quality_rule_results r JOIN quality_rule_executions e ON e.id=r.execution_id "
            "WHERE e.dataset_id=? AND r.rule_id_snapshot=?", (dataset["id"], rule_id),
        ).fetchone()[0]
        rows = conn.execute(
            "SELECT r.*,e.executed_at,e.id AS execution_id FROM quality_rule_results r "
            "JOIN quality_rule_executions e ON e.id=r.execution_id WHERE e.dataset_id=? AND r.rule_id_snapshot=? "
            "ORDER BY e.executed_at DESC,e.id DESC LIMIT ? OFFSET ?",
            (dataset["id"], rule_id, page_size, (page - 1) * page_size),
        ).fetchall()
    return {"items": [{"execution_id": row["execution_id"], "executed_at": row["executed_at"],
                        "rule_id": row["rule_id_snapshot"], "rule_name": row["rule_name"], "status": row["status"],
                        "affected_count": row["affected_count"], "total_count": row["total_count"],
                        "failure_percentage": row["failure_percentage"], "rule_score": row["rule_score"],
                        "message": row["message"]} for row in rows], "page": page, "page_size": page_size, "total": total}


def _get_rule_dataset(conn: sqlite3.Connection, schema_name: str, table_name: str) -> sqlite3.Row:
    return _dataset(conn, schema_name, table_name)


def compare_executions(schema_name: str, table_name: str, baseline_id: int, comparison_id: int) -> dict[str, Any]:
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        baseline = _execution_details(conn, baseline_id, dataset["id"])
        comparison = _execution_details(conn, comparison_id, dataset["id"])
    before = {item["rule_id"]: item for item in baseline["results"]}
    after = {item["rule_id"]: item for item in comparison["results"]}
    changes = []
    for rule_id in sorted(set(before) | set(after)):
        left, right = before.get(rule_id), after.get(rule_id)
        if left is None:
            direction = "new"
        elif right is None:
            direction = "removed"
        elif left["rule_type"] != right["rule_type"] or left["column_name"] != right["column_name"] or left["parameters"] != right["parameters"]:
            direction = "definition_changed"
        elif left["failure_percentage"] is None or right["failure_percentage"] is None:
            direction = "incomparable"
        elif right["failure_percentage"] < left["failure_percentage"]:
            direction = "improved"
        elif right["failure_percentage"] > left["failure_percentage"]:
            direction = "worsened"
        else:
            direction = "unchanged"
        changes.append({"rule_id": rule_id, "rule_name": (right or left)["rule_name"],
                        "baseline": left, "comparison": right, "change": direction})
    score_delta = lambda key: (None if baseline[key] is None or comparison[key] is None else round(comparison[key] - baseline[key], 2))
    return {"baseline_execution_id": baseline_id, "comparison_execution_id": comparison_id,
            "score_deltas": {"profile_score": score_delta("profile_score"), "rules_score": score_delta("rules_score"),
                             "combined_score": score_delta("combined_score")}, "rules": changes}
