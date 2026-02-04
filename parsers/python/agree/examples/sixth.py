from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# [agree:tournament:source]
class Tournament(BaseModel):
    id: int
    name: str
    game_id: int
    prize_pool: float
    start_date: datetime
    end_date: datetime | None = None
    participants: list[int] = []
    rules: dict[str, Any] = {}


# [agree:tournament:all]
class TournamentAll(BaseModel):
    id: int
    name: str
    game_id: int
    prize_pool: float
    start_date: datetime
    end_date: datetime | None = None
    participants: list[int] = []
    rules: dict[str, Any] = {}


# random comment
# [agree:payment:source]
# another comment here
class Payment(BaseModel):
    id: int
    user_id: int
    amount: float
    currency: str = "USD"
    status: str
    method: str
    created_at: datetime
    metadata: dict[str, str] = {}


# [agree:payment:some]
class PaymentRefund(BaseModel):
    payment_id: int
    amount: float
    reason: str
    refunded_at: datetime


class Notification(BaseModel):
    user_id: int
    message: str
    read: bool = False
    created_at: datetime
