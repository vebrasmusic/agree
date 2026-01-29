import libcst as cst
from libcst import metadata
from rich import print as pprint

from agree.schemas import AgreeDto
from agree.visitors import FindAgreeBlockMatcher


def extract(source: str):
    """Extract agree entities from Python source code."""
    source_tree = cst.parse_module(source)
    matcher = FindAgreeBlockMatcher()
    # wrapper for line nums
    wrapper = metadata.MetadataWrapper(source_tree)

    wrapper.visit(matcher)

    # now with matcher. entities, want to json serialize and push out to serial out
    reformat_and_print_entities(matcher)


def reformat_and_print_entities(matcher: FindAgreeBlockMatcher):
    dto = AgreeDto(entities=([entity for entity in matcher.entities.values()]))
    pprint(dto.model_dump_json())
