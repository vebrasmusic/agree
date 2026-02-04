from __future__ import annotations

from datetime import datetime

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


# [agree:player:all]
class PlayerAll(BaseModel):
    id: int
    name: str
    team_id: int
    position: str
    number: int
    stats: dict[str, float] = {}
    active: bool = True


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
# [agree:match:all]
class MatchAll(BaseModel):
    id: int
    home_team_id: int
    away_team_id: int
    scheduled_at: datetime
    venue: str
    status: str
    score: dict[str, int] | None = None


class Season(BaseModel):
    id: int
    year: int
    name: str
    active: bool
