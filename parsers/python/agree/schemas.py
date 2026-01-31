from typing import DefaultDict, Literal
from pydantic import BaseModel, ConfigDict, RootModel
from pydantic.alias_generators import to_camel


AgreeType = Literal["some", "source", "partial"]


class AgreeBase(BaseModel):
    model_config = ConfigDict(
        alias_generator=to_camel, validate_by_alias=False, serialize_by_alias=True
    )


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
