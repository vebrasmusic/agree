from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# [agree:payment:some]
class PaymentCreate(BaseModel):
    user_id: int
    amount: float
    currency: str = "USD"
    method: str
    metadata: dict[str, str] = {}


# noise comment here
# [agree:player:some]
# more noise
class PlayerTransfer(BaseModel):
    player_id: int
    from_team_id: int
    to_team_id: int
    transfer_fee: float
    contract_years: int
    completed_at: datetime


# [agree:event:some]
class EventArchive(BaseModel):
    id: int
    archived_at: datetime
    archive_location: str
    metadata: dict[str, Any] = {}


class Subscription(BaseModel):
    id: int
    user_id: int
    plan: str
    active: bool
    price: float
    billing_cycle: str
    next_billing_date: datetime


# [agree:game:some]
class GameAchievement(BaseModel):
    id: int
    game_id: int
    name: str
    description: str
    points: int
    rarity: str
    icon_url: str | None = None
