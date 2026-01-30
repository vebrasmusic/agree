import libcst as cst
from libcst import metadata

from agree.schemas import AgreeDto
from agree.visitors import FindAgreeBlockMatcher


def extract(source: str, file_path: str | None = None):
    """Extract agree entities from Python source code."""
    source_tree = cst.parse_module(source)
    matcher = FindAgreeBlockMatcher(file_path=file_path)
    # wrapper for line nums
    wrapper = metadata.MetadataWrapper(source_tree)

    wrapper.visit(matcher)

    # now with matcher. entities, want to json serialize and push out to serial out
    return matcher.entities
