"""Read-only dataset profiling and persisted point-in-time quality assessments."""

import json
import math
import re
import sqlite3
from datetime import date, datetime, time, timezone
from typing import Any

from fastapi import HTTPException

from app.database import get_connection
from app.services.governance_service import _dataset


MAX_PROFILE_COLUMNS = 256
_INTEGER_RE = re.compile(r"^[+-]?\d+$")
_NUMERIC_RE = re.compile(r"^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$")


def _declared_kind(declared_type: str | None) -> str | None:
    text = (declared_type or "").strip().casefold()
    if not text:
        return None
    if "bool" in text:
        return "boolean"
    if any(token in text for token in ("date", "time")):
        return "date"
    if "int" in text:
        return "integer"
    if any(token in text for token in ("real", "floa", "doub", "numeric", "decimal")):
        return "numeric"
    if any(token in text for token in ("char", "clob", "text", "varchar")):
        return "text"
    if "blob" in text:
        return "blob"
    return None


def _blank_kind(value: Any) -> int:
    if not isinstance(value, str):
        return 0
    if value == "":
        return 1
    if not value.strip():
        return 2
    return 0


def _number(value: Any) -> float | None:
    if isinstance(value, bool):
        return float(int(value))
    if isinstance(value, (int, float)):
        number = float(value)
    elif isinstance(value, str) and _NUMERIC_RE.fullmatch(value.strip()):
        try:
            number = float(value.strip())
        except ValueError:
            return None
    else:
        return None
    return number if math.isfinite(number) else None


def _convertible(value: Any, expected: str | None) -> int:
    if value is None:
        return 1
    if expected is None:
        return 1
    if expected == "integer":
        if isinstance(value, bool) or isinstance(value, int):
            return 1
        if isinstance(value, float):
            return int(value.is_integer())
        return int(isinstance(value, str) and bool(_INTEGER_RE.fullmatch(value.strip())))
    if expected == "numeric":
        return int(_number(value) is not None)
    if expected == "boolean":
        if isinstance(value, (bool, int)):
            return int(value in (0, 1))
        return int(isinstance(value, str) and value.strip().casefold() in {"0", "1", "true", "false"})
    if expected == "date":
        if not isinstance(value, str):
            return 0
        candidate = value.strip().replace("Z", "+00:00")
        for parser in (datetime.fromisoformat, date.fromisoformat, time.fromisoformat):
            try:
                parser(candidate)
                return 1
            except ValueError:
                continue
        return 0
    if expected == "text":
        return int(isinstance(value, str))
    if expected == "blob":
        return int(isinstance(value, bytes))
    return 1


def _date_value(value: Any) -> str | None:
    if not isinstance(value, str):
        return None
    candidate = value.strip().replace("Z", "+00:00")
    for parser in (datetime.fromisoformat, date.fromisoformat, time.fromisoformat):
        try:
            return parser(candidate).isoformat()
        except ValueError:
            continue
    return None


def _quote_identifier(identifier: str) -> str:
    return '"' + identifier.replace('"', '""') + '"'


def _detected_type(type_counts: dict[str, int]) -> str:
    present = {name for name, count in type_counts.items() if count}
    if not present:
        return "empty"
    if present == {"integer"}:
        return "integer"
    if present <= {"integer", "real"}:
        return "numeric"
    if present == {"text"}:
        return "text"
    if present == {"blob"}:
        return "blob"
    return "mixed"


def _types_compatible(expected: str | None, type_counts: dict[str, int]) -> bool:
    if expected is None:
        return True
    present = {name for name, count in type_counts.items() if count}
    if not present:
        return True
    accepted = {
        "integer": {"integer"},
        "numeric": {"integer", "real"},
        "boolean": {"integer"},
        "date": {"text"},
        "text": {"text"},
        "blob": {"blob"},
    }[expected]
    return present <= accepted


def _ratio_good(bad: int, total: int) -> float | None:
    return None if total <= 0 else max(0.0, 1.0 - bad / total)


def _weighted_score(components: list[tuple[str, float, float]]) -> tuple[float | None, list[dict[str, Any]]]:
    # Tuples are (name, metric score in [0,1], raw weight); unavailable metrics are omitted.
    if not components:
        return None, []
    weight_total = sum(weight for _, _, weight in components)
    details = [
        {"metric": name, "score": round(score * 100, 2), "raw_weight": weight,
         "normalized_weight": round(weight / weight_total, 4)}
        for name, score, weight in components
    ]
    final = sum(score * weight for _, score, weight in components) / weight_total * 100
    return round(final, 2), details


def _profile_with_connection(conn: sqlite3.Connection, schema_name: str, table_name: str) -> dict[str, Any]:
    dataset = _dataset(conn, schema_name, table_name)
    physical_name = dataset["table_name"]
    table_sql = _quote_identifier(physical_name)
    physical_columns = conn.execute(f"PRAGMA table_info({table_sql})").fetchall()
    if len(physical_columns) > MAX_PROFILE_COLUMNS:
        raise HTTPException(status_code=422, detail=f"El perfilado admite hasta {MAX_PROFILE_COLUMNS} columnas por evaluación.")
    metadata_rows = conn.execute(
        "SELECT column_name,data_type FROM dataset_columns WHERE dataset_id=?", (dataset["id"],)
    ).fetchall()
    declared_by_name = {row["column_name"].casefold(): row["data_type"] for row in metadata_rows}
    conn.create_function("dq_blank_kind", 1, _blank_kind, deterministic=True)
    conn.create_function("dq_number", 1, _number, deterministic=True)
    conn.create_function("dq_convertible", 2, _convertible, deterministic=True)
    conn.create_function("dq_date", 1, _date_value, deterministic=True)

    row_count = int(conn.execute(f"SELECT COUNT(*) FROM {table_sql}").fetchone()[0])
    column_names = [row["name"] for row in physical_columns]
    if row_count and column_names:
        grouped = ",".join(_quote_identifier(name) for name in column_names)
        duplicate_rows = int(conn.execute(
            f"SELECT COALESCE(SUM(n-1),0) FROM (SELECT COUNT(*) AS n FROM {table_sql} "
            f"GROUP BY {grouped} HAVING COUNT(*)>1)"
        ).fetchone()[0])
    else:
        duplicate_rows = 0

    columns: list[dict[str, Any]] = []
    findings: list[dict[str, Any]] = []
    null_total = 0
    blank_total = 0
    text_total = 0
    invalid_total = 0
    eligible_total = 0
    for physical in physical_columns:
        name = physical["name"]
        identifier = _quote_identifier(name)
        declared_type = declared_by_name.get(name.casefold()) or physical["type"] or ""
        expected = _declared_kind(declared_type)
        aggregate = conn.execute(
            f"""SELECT COUNT(*) AS row_count,
                       SUM(CASE WHEN {identifier} IS NULL THEN 1 ELSE 0 END) AS null_count,
                       COUNT(DISTINCT {identifier}) AS distinct_count,
                       SUM(CASE WHEN typeof({identifier})='integer' THEN 1 ELSE 0 END) AS integer_count,
                       SUM(CASE WHEN typeof({identifier})='real' THEN 1 ELSE 0 END) AS real_count,
                       SUM(CASE WHEN typeof({identifier})='text' THEN 1 ELSE 0 END) AS text_count,
                       SUM(CASE WHEN typeof({identifier})='blob' THEN 1 ELSE 0 END) AS blob_count,
                       SUM(CASE WHEN dq_blank_kind({identifier})=1 THEN 1 ELSE 0 END) AS empty_string_count,
                       SUM(CASE WHEN dq_blank_kind({identifier})=2 THEN 1 ELSE 0 END) AS whitespace_count,
                       SUM(CASE WHEN typeof({identifier})='text' THEN length({identifier}) END) AS text_length_sum,
                       MIN(CASE WHEN typeof({identifier})='text' THEN length({identifier}) END) AS text_length_min,
                       MAX(CASE WHEN typeof({identifier})='text' THEN length({identifier}) END) AS text_length_max,
                       MIN(dq_number({identifier})) AS numeric_min,
                       MAX(dq_number({identifier})) AS numeric_max,
                       MIN(dq_date({identifier})) AS date_min,
                       MAX(dq_date({identifier})) AS date_max,
                       SUM(CASE WHEN {identifier} IS NOT NULL AND dq_blank_kind({identifier})=0
                                AND dq_convertible({identifier},?)=0 THEN 1 ELSE 0 END) AS invalid_count,
                       SUM(CASE WHEN {identifier} IS NOT NULL AND dq_blank_kind({identifier})=0 THEN 1 ELSE 0 END) AS eligible_count
                FROM {table_sql}""",
            (expected,),
        ).fetchone()
        null_count = int(aggregate["null_count"] or 0)
        non_null_count = int(aggregate["row_count"] or 0) - null_count
        distinct_count = int(aggregate["distinct_count"] or 0)
        unique_value_count = int(conn.execute(
            f"SELECT COUNT(*) FROM (SELECT {identifier} FROM {table_sql} WHERE {identifier} IS NOT NULL "
            f"GROUP BY {identifier} HAVING COUNT(*)=1)"
        ).fetchone()[0]) if non_null_count else 0
        type_counts = {
            "integer": int(aggregate["integer_count"] or 0),
            "real": int(aggregate["real_count"] or 0),
            "text": int(aggregate["text_count"] or 0),
            "blob": int(aggregate["blob_count"] or 0),
        }
        detected = _detected_type(type_counts)
        empty_count = int(aggregate["empty_string_count"] or 0)
        whitespace_count = int(aggregate["whitespace_count"] or 0)
        blank_count = empty_count + whitespace_count
        invalid_count = int(aggregate["invalid_count"] or 0) if expected else 0
        eligible_count = int(aggregate["eligible_count"] or 0) if expected else 0
        null_total += null_count
        blank_total += blank_count
        text_total += type_counts["text"]
        invalid_total += invalid_count
        eligible_total += eligible_count
        type_mismatch = not _types_compatible(expected, type_counts)

        col_components: list[tuple[str, float, float]] = []
        if row_count:
            col_components.append(("completeness", _ratio_good(null_count, row_count) or 0.0, 0.60))
        if type_counts["text"]:
            col_components.append(("nonblank_text", _ratio_good(blank_count, type_counts["text"]) or 0.0, 0.15))
        if eligible_count:
            col_components.append(("declared_type_validity", _ratio_good(invalid_count, eligible_count) or 0.0, 0.25))
        column_score, column_components = _weighted_score(col_components)
        item = {
            "name": name,
            "declared_type": declared_type,
            "detected_type": detected,
            "storage_type_counts": type_counts,
            "row_count": row_count,
            "non_null_count": non_null_count,
            "null_count": null_count,
            "null_percentage": round(null_count / row_count * 100, 2) if row_count else 0.0,
            "distinct_value_count": distinct_count,
            "unique_value_count": unique_value_count,
            "duplicate_value_count": max(0, non_null_count - distinct_count),
            "empty_string_count": empty_count,
            "whitespace_only_count": whitespace_count,
            "type_conversion_failure_count": invalid_count,
            "type_conversion_supported": expected is not None,
            "type_mismatch": type_mismatch,
            "minimum": aggregate["numeric_min"] if expected in {"integer", "numeric"} or detected == "numeric" else None,
            "maximum": aggregate["numeric_max"] if expected in {"integer", "numeric"} or detected == "numeric" else None,
            "date_minimum": aggregate["date_min"] if expected == "date" else None,
            "date_maximum": aggregate["date_max"] if expected == "date" else None,
            "text_length_minimum": aggregate["text_length_min"] if type_counts["text"] else None,
            "text_length_maximum": aggregate["text_length_max"] if type_counts["text"] else None,
            "quality_score": column_score,
            "quality_components": column_components,
        }
        columns.append(item)
        if null_count:
            findings.append({"code": "null_values", "severity": "info", "column_name": name, "count": null_count,
                             "score_component": "completeness",
                             "message": "La columna contiene valores NULL; se reportan para evaluación, no se asumen como error."})
        if row_count and non_null_count == 0:
            findings.append({"code": "empty_column", "severity": "warning", "column_name": name, "count": row_count,
                             "score_component": "completeness",
                             "message": "Todos los valores observados de la columna son NULL."})
        if empty_count:
            findings.append({"code": "empty_strings", "severity": "warning", "column_name": name, "count": empty_count,
                             "score_component": "nonblank_text",
                             "message": "La columna contiene cadenas vacías (longitud cero)."})
        if whitespace_count:
            findings.append({"code": "whitespace_only_values", "severity": "warning", "column_name": name, "count": whitespace_count,
                             "score_component": "nonblank_text",
                             "message": "La columna contiene cadenas compuestas únicamente por espacios en blanco."})
        if row_count > 1 and distinct_count == 1 and non_null_count:
            findings.append({"code": "constant_column", "severity": "info", "column_name": name, "count": non_null_count,
                             "message": "Todos los valores no nulos observados son iguales."})
        if type_mismatch:
            findings.append({"code": "declared_detected_type_mismatch", "severity": "warning", "column_name": name,
                             "count": non_null_count, "message": f"El tipo declarado {declared_type!r} no coincide con los tipos SQLite detectados."})
        if declared_type and expected is None:
            findings.append({"code": "unsupported_declared_type", "severity": "info", "column_name": name,
                             "count": 0, "message": "El tipo declarado no está entre los tipos compatibles con conversión automática; no se penaliza."})
        if invalid_count:
            findings.append({"code": "type_conversion_failures", "severity": "warning", "column_name": name,
                             "count": invalid_count, "score_component": "declared_type_validity",
                             "message": "Hay valores no vacíos que no pueden convertirse al tipo declarado."})

    cell_count = row_count * len(columns)
    text_values = text_total
    global_components: list[tuple[str, float, float]] = []
    if cell_count:
        global_components.append(("completeness", _ratio_good(null_total, cell_count) or 0.0, 0.50))
    if row_count:
        global_components.append(("row_uniqueness", _ratio_good(duplicate_rows, row_count) or 0.0, 0.20))
    if text_values:
        global_components.append(("nonblank_text", _ratio_good(blank_total, text_values) or 0.0, 0.10))
    if eligible_total:
        global_components.append(("declared_type_validity", _ratio_good(invalid_total, eligible_total) or 0.0, 0.20))
    score, score_components = _weighted_score(global_components) if row_count else (None, [])
    if row_count == 0:
        findings.append({"code": "empty_dataset", "severity": "warning", "column_name": None, "count": 0,
                         "message": "El dataset no contiene filas; la puntuación no es evaluable."})
    if duplicate_rows:
        findings.append({"code": "duplicate_rows", "severity": "warning", "column_name": None, "count": duplicate_rows,
                         "score_component": "row_uniqueness",
                         "message": "Cantidad de filas repetidas adicionales después de conservar una ocurrencia por combinación."})

    now = datetime.now(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    return {
        "dataset": {"id": dataset["id"], "schema_name": dataset["schema_name"], "table_name": dataset["table_name"]},
        "generated_at": now,
        "statistics": {
            "row_count": row_count,
            "column_count": len(columns),
            "duplicate_row_count": duplicate_rows,
            "null_value_count": null_total,
            "cell_count": cell_count,
            "null_percentage": round(null_total / cell_count * 100, 2) if cell_count else 0.0,
            "fully_empty_column_count": sum(1 for col in columns if row_count and col["non_null_count"] == 0),
        },
        "quality": {"score": score, "status": "complete" if row_count else "not_evaluable",
                    "components": score_components},
        "columns": columns,
        "findings": findings,
        "approximate": False,
        "limitations": ["El perfilado lee todas las filas; detectar filas duplicadas puede requerir ordenamiento temporal SQLite.",
                        f"Se permiten hasta {MAX_PROFILE_COLUMNS} columnas por evaluación."],
    }


def get_dataset_profile(schema_name: str, table_name: str) -> dict[str, Any]:
    try:
        with get_connection(readonly=True) as conn:
            return _profile_with_connection(conn, schema_name, table_name)
    except sqlite3.DatabaseError as exc:
        raise HTTPException(status_code=422, detail="No se pudo completar el análisis de calidad del dataset.") from exc


def evaluate_dataset_quality(schema_name: str, table_name: str) -> dict[str, Any]:
    report = get_dataset_profile(schema_name, table_name)
    serialized = json.dumps(report, ensure_ascii=False, allow_nan=False, separators=(",", ":"))
    dataset = report["dataset"]
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        current = conn.execute(
            "SELECT id FROM datasets_catalog WHERE id=? AND schema_name=? AND table_name=? COLLATE NOCASE",
            (dataset["id"], dataset["schema_name"], dataset["table_name"]),
        ).fetchone()
        if current is None:
            raise HTTPException(status_code=404, detail="El dataset desapareció antes de persistir la evaluación.")
        cursor = conn.execute(
            "INSERT INTO quality_assessments(dataset_id,schema_name,table_name,overall_score,evaluation_status,report_json) "
            "VALUES(?,?,?,?,?,?)",
            (dataset["id"], dataset["schema_name"], dataset["table_name"], report["quality"]["score"],
             report["quality"]["status"], serialized),
        )
        assessment_id = int(cursor.lastrowid)
    report["evaluation_id"] = assessment_id
    return report


def list_dataset_evaluations(schema_name: str, table_name: str, *, page: int = 1, page_size: int = 50) -> dict[str, Any]:
    if page < 1 or not 1 <= page_size <= 200:
        raise HTTPException(status_code=422, detail="page debe ser >= 1 y page_size debe estar entre 1 y 200.")
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        total = conn.execute("SELECT COUNT(*) FROM quality_assessments WHERE dataset_id=?", (dataset["id"],)).fetchone()[0]
        rows = conn.execute(
            "SELECT id,assessed_at,overall_score,evaluation_status FROM quality_assessments "
            "WHERE dataset_id=? ORDER BY assessed_at DESC,id DESC LIMIT ? OFFSET ?",
            (dataset["id"], page_size, (page - 1) * page_size),
        ).fetchall()
    return {"items": [dict(row) for row in rows], "page": page, "page_size": page_size, "total": total}


def get_dataset_evaluation(schema_name: str, table_name: str, evaluation_id: int) -> dict[str, Any]:
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        row = conn.execute(
            "SELECT report_json FROM quality_assessments WHERE dataset_id=? AND id=?",
            (dataset["id"], evaluation_id),
        ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail="Evaluación de calidad no encontrada.")
    return json.loads(row["report_json"])
