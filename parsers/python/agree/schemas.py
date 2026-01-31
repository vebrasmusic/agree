from typing import DefaultDict, Literal
from pydantic import BaseModel, RootModel


AgreeType = Literal["some", "source", "partial"]


class AgreeBase(BaseModel):
    pass


class AgreeAttribute(AgreeBase):
    name: str
    starting_line_number: int
    types: list[str] = []


class AgreeSchema(AgreeBase):
    name: str
    starting_line_number: int
    agree_type: AgreeType | None = None
    attributes: list[AgreeAttribute] = []
    file_path: str | None = None


class AgreeEntity(AgreeBase):
    name: str
    source_schema: AgreeSchema | None = None
    other_schemas: list[AgreeSchema] = []


AgreeMultiMap = RootModel[DefaultDict[str, list[AgreeSchema]]]
