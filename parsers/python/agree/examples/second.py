from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# [agree:user:source]
class UserSource(BaseModel):
    id: int
    username: str
    email: str
    is_active: bool = True
    created_at: datetime
    preferences: dict[str, Any] = {}


# [agree:user:all]
class UserUpdate(BaseModel):
    id: int
    username: str
    email: str
    is_active: bool = True
    created_at: datetime
    preferences: dict[str, Any] = {}


# [agree:product:source]
class Product(BaseModel):
    id: int
    name: str
    price: float
    category: str
    in_stock: bool
    tags: list[str] = []
    metadata: dict[str, Any] = {}


class Cart(BaseModel):
    user_id: int
    items: list[dict[str, Any]]
    total: float


# [agree:event:some]
class EventDelete(BaseModel):
    id: int
    deleted_at: datetime
    reason: str | None = None
