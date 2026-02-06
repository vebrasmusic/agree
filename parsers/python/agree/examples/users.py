from __future__ import annotations

from datetime import datetime
from typing import Any

from pydantic import BaseModel


# ============================================================================
# USER DOMAIN
# ============================================================================

# [agree:user:source]
class User(BaseModel):
    """Source model for user entities"""
    user_id: int
    username: str
    email: str
    is_active: bool
    role: str
    created_at: datetime
    profile: dict[str, Any] = {}


# [agree:user:some]
class UserPartial(BaseModel):
    """Correctly implements 'some' - subset of fields with matching types"""
    user_id: int
    username: str
    email: str


# [agree:user:all]
class UserComplete(BaseModel):
    """Correctly implements 'all' - all fields with matching types"""
    user_id: int
    username: str
    email: str
    is_active: bool
    role: str
    created_at: datetime
    profile: dict[str, Any] = {}


# [agree:user:some]
class UserBadSome(BaseModel):
    """INCORRECT: has extra field not in source (phone)"""
    user_id: int
    username: str
    phone: str  # NOT IN SOURCE - should fail validation


# [agree:user:all]
class UserWrongAll(BaseModel):
    """INCORRECT: all fields present but wrong type for is_active"""
    user_id: int
    username: str
    email: str
    is_active: str  # WRONG TYPE - should be bool, will fail validation
    role: str
    created_at: datetime
    profile: dict[str, Any] = {}


# Untagged model - should be ignored
class UserSession(BaseModel):
    session_id: str
    user_id: int
    expires_at: datetime
