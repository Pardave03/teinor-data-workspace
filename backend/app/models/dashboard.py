from typing import List, Optional
from pydantic import BaseModel


class LabelValueItem(BaseModel):
    label: str
    value: float


class DashboardSummaryResponse(BaseModel):
    total_tables: int
    total_records: int
    analyzed_table: Optional[str] = None
    total_sales: Optional[float] = None
    total_revenue: Optional[float] = None
    sales_by_date: List[LabelValueItem] = []
    sales_by_category: List[LabelValueItem] = []
    top_products: List[LabelValueItem] = []
