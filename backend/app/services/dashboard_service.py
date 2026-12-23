from typing import Optional

from app.database import get_connection
from app.services.upload_service import validate_identifier
from app.services.dataset_identity import ensure_dataset_binding


def _pick_column(columns: set[str], candidates: list[str]) -> Optional[str]:
    for c in candidates:
        if c in columns:
            return c
    return None


def get_dashboard_summary(table_name: Optional[str] = None) -> dict:
    with get_connection(readonly=True) as conn:
        catalog = conn.execute(
            "SELECT schema_name, table_name, row_count FROM datasets_catalog ORDER BY id DESC"
        ).fetchall()
        for item in catalog:
            ensure_dataset_binding(conn, item["schema_name"], item["table_name"])

        total_tables = len(catalog)
        total_records = sum(int(r["row_count"] or 0) for r in catalog)

        if not catalog:
            return {
                "total_tables": 0,
                "total_records": 0,
                "analyzed_table": None,
                "total_sales": None,
                "total_revenue": None,
                "sales_by_date": [],
                "sales_by_category": [],
                "top_products": [],
            }

        target = (
            validate_identifier(table_name, "tabla")
            if table_name and table_name.strip()
            else catalog[0]["table_name"]
        )

        target_record = next((r for r in catalog if r["table_name"].casefold() == target.casefold()), None)
        if target_record is None:
            return {
                "total_tables": total_tables,
                "total_records": total_records,
                "analyzed_table": None,
                "total_sales": None,
                "total_revenue": None,
                "sales_by_date": [],
                "sales_by_category": [],
                "top_products": [],
            }

        target = ensure_dataset_binding(conn, target_record["schema_name"], target_record["table_name"])

        cols_info = conn.execute(f'PRAGMA table_info("{target}")').fetchall()
        cols = {r["name"].lower(): r["name"] for r in cols_info}
        col_keys = set(cols.keys())

        qty_key = _pick_column(col_keys, ["cantidad", "quantity", "qty", "unidades"])
        price_key = _pick_column(col_keys, ["precio_unitario", "precio", "price"])
        amount_key = _pick_column(col_keys, ["ingresos", "monto", "monto_neto", "total", "revenue"])
        date_key = _pick_column(col_keys, ["fecha", "date", "created_at"])
        cat_key = _pick_column(col_keys, ["categoria", "category", "canal", "segmento"])
        prod_key = _pick_column(col_keys, ["producto", "product", "item", "material"])

        # Expresión de ingreso y ventas según columnas disponibles
        if amount_key:
            rev_expr = f'COALESCE(SUM("{cols[amount_key]}"), 0)'
        elif qty_key and price_key:
            rev_expr = f'COALESCE(SUM("{cols[qty_key]}" * "{cols[price_key]}"), 0)'
        else:
            rev_expr = None

        sales_expr = f'COALESCE(SUM("{cols[qty_key]}"), 0)' if qty_key else None

        total_sales = None
        if sales_expr:
            total_sales = float(conn.execute(f'SELECT {sales_expr} FROM "{target}"').fetchone()[0])

        total_revenue = None
        if rev_expr:
            total_revenue = float(conn.execute(f'SELECT {rev_expr} FROM "{target}"').fetchone()[0])

        metric_expr = rev_expr or sales_expr

        sales_by_date = []
        if date_key and metric_expr:
            rows = conn.execute(
                f'SELECT CAST("{cols[date_key]}" AS TEXT) AS label, {metric_expr} AS value '
                f'FROM "{target}" WHERE "{cols[date_key]}" IS NOT NULL '
                f'GROUP BY "{cols[date_key]}" ORDER BY "{cols[date_key]}" ASC LIMIT 30'
            ).fetchall()
            sales_by_date = [{"label": r["label"], "value": float(r["value"])} for r in rows]

        sales_by_category = []
        if cat_key and metric_expr:
            rows = conn.execute(
                f'SELECT CAST("{cols[cat_key]}" AS TEXT) AS label, {metric_expr} AS value '
                f'FROM "{target}" WHERE "{cols[cat_key]}" IS NOT NULL '
                f'GROUP BY "{cols[cat_key]}" ORDER BY value DESC LIMIT 10'
            ).fetchall()
            sales_by_category = [{"label": r["label"], "value": float(r["value"])} for r in rows]

        top_products = []
        if prod_key and (sales_expr or rev_expr):
            prod_metric = sales_expr or rev_expr
            rows = conn.execute(
                f'SELECT CAST("{cols[prod_key]}" AS TEXT) AS label, {prod_metric} AS value '
                f'FROM "{target}" WHERE "{cols[prod_key]}" IS NOT NULL '
                f'GROUP BY "{cols[prod_key]}" ORDER BY value DESC LIMIT 10'
            ).fetchall()
            top_products = [{"label": r["label"], "value": float(r["value"])} for r in rows]

    return {
        "total_tables": total_tables,
        "total_records": total_records,
        "analyzed_table": target,
        "total_sales": total_sales,
        "total_revenue": total_revenue,
        "sales_by_date": sales_by_date,
        "sales_by_category": sales_by_category,
        "top_products": top_products,
    }
