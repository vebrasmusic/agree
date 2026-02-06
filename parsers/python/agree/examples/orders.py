from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# ============================================================================
# ORDER DOMAIN
# ============================================================================

# [agree:order:source]
class Order(BaseModel):
    """Source model for order entities"""
    order_id: int
    user_id: int
    total: float
    status: str
    items: list[dict[str, Any]]
    created_at: datetime
    notes: str | None = None


# [agree:order:all]
class OrderFull(BaseModel):
    """Correctly implements 'all' - complete match"""
    order_id: int
    user_id: int
    total: float
    status: str
    items: list[dict[str, Any]]
    created_at: datetime
    notes: str | None = None


# [agree:order:some]
class OrderSummary(BaseModel):
    """Correctly implements 'some' - key fields only"""
    order_id: int
    user_id: int
    total: float
    status: str


# [agree:order:some]
class OrderMinimal(BaseModel):
    """Correctly implements 'some' - different subset"""
    order_id: int
    total: float
    created_at: datetime


# [agree:order:all]
class OrderBadAll(BaseModel):
    """INCORRECT: 'all' but wrong type for total (should be float)"""
    order_id: int
    user_id: int
    total: int  # WRONG TYPE - should be float, will fail validation
    status: str
    items: list[dict[str, Any]]
    created_at: datetime
    notes: str | None = None


# [agree:order:some]
class OrderBadSome(BaseModel):
    """INCORRECT: 'some' but has wrong type for status (should be str)"""
    order_id: int
    status: bool  # WRONG TYPE - should be str, will fail validation


# Untagged models - should be ignored
class Payment(BaseModel):
    payment_id: int
    order_id: int
    amount: float
    method: str
    processed_at: datetime


class Shipment(BaseModel):
    shipment_id: int
    order_id: int
    tracking_number: str
    shipped_at: datetime
    delivered_at: datetime | None = None
