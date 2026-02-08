from typing import DefaultDict
from pydantic import BaseModel
from enum import IntEnum


class AgreeType(IntEnum):
    SOURCE = 0
    SOME = 1
    ALL = 2


class Base(BaseModel):
    pass


class Attribute(Base):
    name: str
    starting_line_number: int
    types: list[str] = []
    raw_text: str = ""


class Schema(Base):
    name: str
    starting_line_number: int
    agree_type: AgreeType | None = None
    attributes: list[Attribute] = []
    file_path: str | None = None


class Entity(Base):
    name: str
    source_schema: Schema | None = None
    other_schemas: list[Schema] = []


class Dto(Base):
    multi_maps: list[DefaultDict[str, list[Schema]]] = []
