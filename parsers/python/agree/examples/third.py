from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# [agree:order:source]
class Order(BaseModel):
    id: int
    user_id: int
    total_amount: float
    status: str
    items: list[dict[str, Any]]
    created_at: datetime
    shipping_address: str | None = None


# [agree:order:all]
class OrderAll(BaseModel):
    id: int
    user_id: int
    total_amount: float
    status: str
    items: list[dict[str, Any]]
    created_at: datetime
    shipping_address: str | None = None


# [agree:product:some]
class ProductCreate(BaseModel):
    name: str
    price: float
    category: str
    description: str | None = None
    in_stock: bool = True


# untagged
class Invoice(BaseModel):
    order_id: int
    amount: float
    paid: bool
    due_date: datetime | None = None


# [agree:team:some]
class TeamUpdate(BaseModel):
    id: int
    name: str | None = None
    city: str | None = None
    coach: str | None = None
