import libcst as cst
from libcst import metadata
from rich import print as pprint

from agree.visitors import FindAgreeBlockMatcher


def extract(source: str):
    """Extract agree entities from Python source code."""
    source_tree = cst.parse_module(source)
    matcher = FindAgreeBlockMatcher()
    # wrapper for line nums
    wrapper = metadata.MetadataWrapper(source_tree)

    wrapper.visit(matcher)
    pprint(matcher.entities)
