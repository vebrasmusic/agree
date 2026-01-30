from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# [agree:product:update]
class ProductUpdate(BaseModel):
    id: int
    name: str | None = None
    price: float | None = None
    category: str | None = None
    in_stock: bool | None = None


# [agree:tournament:register]
class TournamentRegister(BaseModel):
    tournament_id: int
    team_id: int
    registered_at: datetime
    registration_fee: float | None = None


# [agree:game:download]
class GameDownload(BaseModel):
    game_id: int
    user_id: int
    platform: str
    version: str
    download_started_at: datetime
    file_size_mb: float


class Message(BaseModel):
    id: int
    from_user_id: int
    to_user_id: int
    content: str
    read: bool = False
    sent_at: datetime


# [agree:player:injury]
class PlayerInjury(BaseModel):
    player_id: int
    injury_type: str
    severity: str
    occurred_at: datetime
    expected_recovery_date: datetime | None = None
    metadata: dict[str, Any] = {}
