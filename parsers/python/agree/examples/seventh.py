from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# [agree:team:create]
class TeamCreate(BaseModel):
    name: str
    city: str | None = None
    founded_year: int | None = None
    logo_url: str | None = None


# [agree:player:stats]
class PlayerStats(BaseModel):
    player_id: int
    season_id: int
    games_played: int
    points: int
    assists: int
    rebounds: int = 0
    updated_at: datetime


# [agree:match:create]
class MatchCreate(BaseModel):
    home_team_id: int
    away_team_id: int
    scheduled_at: datetime
    venue: str
    tournament_id: int | None = None


class Ticket(BaseModel):
    id: int
    match_id: int
    seat: str
    price: float
    purchased_by: int | None = None


# [agree:product:delete]
class ProductDelete(BaseModel):
    id: int
    deleted_at: datetime
    reason: str | None = None
