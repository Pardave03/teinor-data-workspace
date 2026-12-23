"""Safe JSON handling for SQLite dataset provenance fields."""

import json
from typing import Any


def _reject_non_json_constant(value: str) -> None:
    raise ValueError(f"Constante JSON no permitida: {value}")


def decode_provenance(raw_value: str | None) -> dict[str, Any]:
    """Decode a provenance object while retaining malformed legacy values.

    Historical malformed text is wrapped in ``_legacy_raw`` instead of being
    discarded. Valid JSON that is not an object is retained in ``_legacy_value``.
    """
    if raw_value is None:
        return {}
    try:
        decoded = json.loads(raw_value, parse_constant=_reject_non_json_constant)
    except (json.JSONDecodeError, TypeError, ValueError):
        return {"_legacy_raw": raw_value}
    if isinstance(decoded, dict):
        return decoded
    return {"_legacy_value": decoded}


def encode_provenance(value: dict[str, Any]) -> str:
    """Serialize provenance as valid UTF-8 JSON without losing Unicode."""
    if not isinstance(value, dict):
        raise TypeError("provenance debe ser un objeto JSON")
    return json.dumps(value, ensure_ascii=False, allow_nan=False, separators=(",", ":"))
