from __future__ import annotations

from pydantic import BaseModel


# ============================================================================
# INVOICE DOMAIN - MULTIPLE MISMATCHES PER SCHEMA
# ============================================================================

# [agree:invoice:source]
class Invoice(BaseModel):
    """Source model for invoice entities"""
    invoice_id: int
    customer_id: int
    total_amount: float
    tax_amount: float
    subtotal: float
    currency: str
    status: str
    issued_date: str
    due_date: str
    is_paid: bool


# [agree:invoice:all]
class InvoiceBadMultiple(BaseModel):
    """✗ INCORRECT: Multiple issues
    - Missing: is_paid (required for 'all')
    - Missing: due_date (required for 'all')
    - Wrong type: total_amount (should be float, is int)
    - Wrong type: subtotal (should be float, is int)
    """
    invoice_id: int
    customer_id: int
    total_amount: int  # WRONG TYPE - should be float
    tax_amount: float
    subtotal: int  # WRONG TYPE - should be float
    currency: str
    status: str
    issued_date: str
    # Missing: due_date
    # Missing: is_paid


# [agree:invoice:some]
class InvoiceSummaryBad(BaseModel):
    """✗ INCORRECT: Multiple issues
    - Wrong type: total_amount (should be float, is str)
    - Wrong type: customer_id (should be int, is str)
    - Extra field: discount_applied (not in source)
    """
    invoice_id: int
    customer_id: str  # WRONG TYPE - should be int
    total_amount: str  # WRONG TYPE - should be float
    status: str
    discount_applied: bool  # EXTRA - not in source


# [agree:invoice:all]
class InvoiceCompleteWrong(BaseModel):
    """✗ INCORRECT: Multiple wrong types
    - Wrong type: tax_amount (should be float, is int)
    - Wrong type: subtotal (should be float, is int)
    - Wrong type: is_paid (should be bool, is str)
    """
    invoice_id: int
    customer_id: int
    total_amount: float
    tax_amount: int  # WRONG TYPE - should be float
    subtotal: int  # WRONG TYPE - should be float
    currency: str
    status: str
    issued_date: str
    due_date: str
    is_paid: str  # WRONG TYPE - should be bool


# [agree:invoice:some]
class InvoicePaymentBad(BaseModel):
    """✗ INCORRECT: Multiple issues
    - Wrong type: total_amount (should be float, is int)
    - Extra field: payment_method (not in source)
    - Extra field: payment_date (not in source)
    """
    invoice_id: int
    total_amount: int  # WRONG TYPE - should be float
    status: str
    is_paid: bool
    payment_method: str  # EXTRA - not in source
    payment_date: str  # EXTRA - not in source


# [agree:invoice:all]
class InvoiceComplete(BaseModel):
    """✓ CORRECT: This one passes perfectly"""
    invoice_id: int
    customer_id: int
    total_amount: float
    tax_amount: float
    subtotal: float
    currency: str
    status: str
    issued_date: str
    due_date: str
    is_paid: bool
