from typing import DefaultDict, Literal
from pydantic import BaseModel


Type = Literal["some", "source", "all"]


class Base(BaseModel):
    pass


class Attribute(Base):
    name: str
    starting_line_number: int
    types: list[str] = []


class Schema(Base):
    name: str
    starting_line_number: int
    agree_type: Type | None = None
    attributes: list[Attribute] = []
    file_path: str | None = None


class Entity(Base):
    name: str
    source_schema: Schema | None = None
    other_schemas: list[Schema] = []


class Dto(Base):
    multi_maps: list[DefaultDict[str, list[Schema]]] = []
