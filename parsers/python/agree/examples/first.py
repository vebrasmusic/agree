from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# completely untagged
class TestNotRunning(BaseModel):
    test_id: int
    golang: bool


# untagged, but similar shape to tagged ones
class Team(BaseModel):
    id: int
    name: str
    city: str | None = None


# [agree:event:source]
class Event(BaseModel):
    id: int
    name: str
    active: bool
    score: float

    description: str | None = None
    value: int | str | None = None

    tags: list[str] = []
    attrs: dict[str, str] = {}
    metadata: dict[str, Any] = {}

    payload: dict[str, Any] | list[Any] | None = None
    created_at: datetime


# tag present, different values
# [agree:event:some]
class EventUpdate(BaseModel):
    id: int
    name: str | None = None
    active: bool | None = None
    score: float | None = None


# tag present, but extra leading comment noise
# some random comment
# [agree:event:all]
# another comment
class EventAll(BaseModel):
    id: int
    name: str
    active: bool
    score: float

    description: str | None = None
    value: int | str | None = None

    tags: list[str] = []
    attrs: dict[str, str] = {}
    metadata: dict[str, Any] = {}

    payload: dict[str, Any] | list[Any] | None = None
    created_at: datetime


# untagged but nested usage
class Match(BaseModel):
    id: int
    event: Event
    team: Team
    started_at: datetime | None = None


# [agree:team:source]
class TeamSource(BaseModel):
    id: int
    name: str
    country: str | None = None
