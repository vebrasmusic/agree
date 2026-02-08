from __future__ import annotations

from pydantic import BaseModel


# ============================================================================
# CUSTOMER DOMAIN - ALL SCHEMAS PASS PERFECTLY
# ============================================================================

# [agree:customer:source]
class Customer(BaseModel):
    """Source model for customer entities"""
    customer_id: int
    email: str
    first_name: str
    last_name: str
    phone: str | None
    address: str
    city: str
    country: str
    created_at: str
    is_verified: bool


# [agree:customer:some]
class CustomerBasic(BaseModel):
    """✓ CORRECT: Basic customer info with matching types"""
    customer_id: int
    email: str
    first_name: str
    last_name: str


# [agree:customer:some]
class CustomerContact(BaseModel):
    """✓ CORRECT: Contact info subset with matching types"""
    email: str
    phone: str | None
    address: str
    city: str
    country: str


# [agree:customer:some]
class CustomerProfile(BaseModel):
    """✓ CORRECT: Profile info subset with matching types"""
    customer_id: int
    first_name: str
    last_name: str
    email: str
    is_verified: bool


# [agree:customer:all]
class CustomerComplete(BaseModel):
    """✓ CORRECT: Complete customer with all fields matching"""
    customer_id: int
    email: str
    first_name: str
    last_name: str
    phone: str | None
    address: str
    city: str
    country: str
    created_at: str
    is_verified: bool


# [agree:customer:some]
class CustomerMinimal(BaseModel):
    """✓ CORRECT: Minimal subset with matching types"""
    customer_id: int
    email: str
