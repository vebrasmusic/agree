from typing import Literal
from pydantic import BaseModel


AgreeType = Literal["some", "source", "partial"]


class AgreeAttribute(BaseModel):
    name: str
    starting_line_number: int
    types: list[str] = []


class AgreeSchema(BaseModel):
    name: str
    starting_line_number: int
    agree_type: AgreeType | None = None
    attributes: list[AgreeAttribute] = []


class AgreeEntity(BaseModel):
    name: str
    source_schema: AgreeSchema | None = None
    other_schemas: list[AgreeSchema] = []
