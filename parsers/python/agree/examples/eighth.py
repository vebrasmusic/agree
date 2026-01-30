from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# [agree:order:cancel]
class OrderCancel(BaseModel):
    id: int
    cancellation_reason: str
    refund_amount: float
    cancelled_at: datetime


# [agree:user:delete]
class UserDelete(BaseModel):
    id: int
    deleted_at: datetime
    data_retention_days: int = 30


# [agree:game:review]
class GameReview(BaseModel):
    id: int
    game_id: int
    user_id: int
    rating: float
    text: str | None = None
    helpful_count: int = 0
    created_at: datetime


class Comment(BaseModel):
    id: int
    user_id: int
    content: str
    parent_id: int | None = None
    likes: int = 0
    created_at: datetime


# [agree:tournament:result]
class TournamentResult(BaseModel):
    tournament_id: int
    winner_id: int
    runner_up_id: int | None = None
    final_standings: list[dict[str, Any]]
    completed_at: datetime
