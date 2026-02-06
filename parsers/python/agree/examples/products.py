from __future__ import annotations

from pydantic import BaseModel


# ============================================================================
# PRODUCT DOMAIN
# ============================================================================

# [agree:product:source]
class Product(BaseModel):
    """Source model for product entities"""
    product_id: int
    name: str
    price: float
    category: str
    in_stock: bool
    tags: list[str] = []


# [agree:product:some]
class ProductUpdate(BaseModel):
    """Correctly implements 'some' - partial fields, types match"""
    product_id: int
    name: str
    price: float


# [agree:product:some]
class ProductCreate(BaseModel):
    """Correctly implements 'some' - different subset, types match"""
    name: str
    price: float
    category: str
    in_stock: bool


# [agree:product:all]
class ProductComplete(BaseModel):
    """Correctly implements 'all' - exact match with source"""
    product_id: int
    name: str
    price: float
    category: str
    in_stock: bool
    tags: list[str] = []


# [agree:product:some]
class ProductBadSome(BaseModel):
    """INCORRECT: 'some' but has wrong type for price (should be float)"""
    product_id: int
    name: str
    price: int  # WRONG TYPE - should be float, will fail validation


# [agree:product:all]
class ProductBadAll(BaseModel):
    """INCORRECT: 'all' but missing 'tags' field"""
    product_id: int
    name: str
    price: float
    category: str
    in_stock: bool
    # Missing: tags field - will fail validation


# Untagged model - should be ignored
class Inventory(BaseModel):
    product_id: int
    warehouse_id: int
    quantity: int
