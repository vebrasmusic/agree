from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# [agree:player:source]
class Player(BaseModel):
    id: int
    name: str
    team_id: int
    position: str
    number: int
    stats: dict[str, float] = {}
    active: bool = True


# [agree:player:update]
class PlayerUpdate(BaseModel):
    id: int
    team_id: int | None = None
    position: str | None = None
    active: bool | None = None


# [agree:match:source]
class MatchSource(BaseModel):
    id: int
    home_team_id: int
    away_team_id: int
    scheduled_at: datetime
    venue: str
    status: str
    score: dict[str, int] | None = None


# some noise comment
# [agree:match:result]
class MatchResult(BaseModel):
    match_id: int
    winner_team_id: int | None = None
    home_score: int
    away_score: int
    completed_at: datetime


class Season(BaseModel):
    id: int
    year: int
    name: str
    active: bool
