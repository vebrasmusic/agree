from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# [agree:game:source]
class Game(BaseModel):
    id: int
    title: str
    genre: str
    platform: list[str]
    release_date: datetime
    rating: float | None = None
    publisher: str
    metadata: dict[str, Any] = {}


# [agree:game:all]
class GameAll(BaseModel):
    id: int
    title: str
    genre: str
    platform: list[str]
    release_date: datetime
    rating: float | None = None
    publisher: str
    metadata: dict[str, Any] = {}


# [agree:user:some]
class UserProfile(BaseModel):
    user_id: int
    display_name: str
    avatar_url: str | None = None
    bio: str | None = None
    level: int = 1
    achievements: list[str] = []


class GameSession(BaseModel):
    user_id: int
    game_id: int
    started_at: datetime
    duration_seconds: int | None = None
    score: int = 0


# [agree:event:some]
class EventCreate(BaseModel):
    name: str
    active: bool = True
    score: float = 0.0
    created_at: datetime
