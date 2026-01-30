from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# [agree:match:postpone]
class MatchPostpone(BaseModel):
    match_id: int
    original_date: datetime
    new_date: datetime
    reason: str


# [agree:team:stats]
class TeamStats(BaseModel):
    team_id: int
    season_id: int
    wins: int
    losses: int
    draws: int = 0
    points: int
    goals_for: int = 0
    goals_against: int = 0


# [agree:user:login]
class UserLogin(BaseModel):
    username: str
    password: str
    ip_address: str | None = None
    user_agent: str | None = None


class AuditLog(BaseModel):
    id: int
    user_id: int
    action: str
    resource_type: str
    resource_id: int
    timestamp: datetime
    metadata: dict[str, Any] = {}


# [agree:order:ship]
class OrderShip(BaseModel):
    order_id: int
    carrier: str
    tracking_number: str
    shipped_at: datetime
    estimated_delivery: datetime | None = None
