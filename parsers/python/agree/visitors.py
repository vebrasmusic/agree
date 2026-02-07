from collections import defaultdict
from typing import DefaultDict, Optional
import libcst as cst
from libcst import metadata
import libcst.matchers as m

from agree.schemas import Attribute, Schema, AgreeType


class FindAgreeBlockMatcher(m.MatcherDecoratableVisitor):
    METADATA_DEPENDENCIES = (metadata.PositionProvider,)

    def __init__(self, file_path: str | None = None, module: cst.Module | None = None) -> None:
        super().__init__()
        self.file_path = file_path
        self.module = module  # Store reference to module for code_for_node()

        # only thing about a stack, we will have errors if there are nested things
        # that I didn't consider
        #
        # have to design this a little better.
        # per class (which is what im checking really), the whole stack should reset. but this is per module. so once a class is done then stack should be empty.
        # so really we don't wanna store attributes. wanna store a lose dict of dict of dicts to fit the entity setup we want in agree types
        self.stack: list[str] = []
        self.entities: DefaultDict[str, list[Schema]] = defaultdict(list)

        self.current_entity: str | None = None
        self.current_schema: Schema | None = None
        self.current_attr: Attribute | None = None

        # do i even need maps here? for lower level. bc ik when im in an attr or class
        # in theory could just have a list[str] 'current_attr_types'

        """
        only thing that may have to be accessed repeatedly is entity, so index map by that
        {
            "event": [
                {
                    name: str
                    starting_line_number: int
                    agree_type: AgreeType
                    attributes: list[Attribute] = []
                }
            ]
        }

        """

    @m.call_if_inside(
        m.ClassDef(
            leading_lines=[
                m.ZeroOrMore(),
                m.EmptyLine(
                    comment=m.Comment(
                        value=m.MatchIfTrue(lambda value: "[agree" in value)
                    )
                ),
                m.ZeroOrMore(),
            ]
        )
    )
    def visit_ClassDef(self, node: "cst.ClassDef") -> Optional[bool]:
        pos = self.get_metadata(metadata.PositionProvider, node).start
        schema_name = node.name.value

        self.current_schema = Schema(
            name=schema_name,
            starting_line_number=pos.line,
            agree_type=None,
            file_path=self.file_path,
        )
        self.stack.append(schema_name)
        return True

    @m.call_if_inside(
        m.ClassDef(
            leading_lines=[
                m.ZeroOrMore(),
                m.EmptyLine(
                    comment=m.Comment(
                        value=m.MatchIfTrue(lambda value: "[agree" in value)
                    )
                ),
                m.ZeroOrMore(),
            ]
        )
    )
    def leave_ClassDef(self, original_node: "cst.ClassDef") -> None:
        self.stack.pop()
        if not self.current_entity or not self.current_schema:
            return

        self.entities[self.current_entity].append(self.current_schema)

        self.current_schema = None
        self.current_entity = None

    # handle figuring out what type of agree this is
    @m.call_if_inside(m.Comment(value=m.MatchIfTrue(lambda value: "[agree" in value)))
    def visit_Comment(self, node: "cst.Comment") -> Optional[bool]:
        # [agree:{entity}:{agree_type}]
        if not self.current_schema:
            return False

        split_str = node.value.split(":")
        self.current_entity = split_str[1]
        agree_type_str = split_str[2][:-1]

        # map string to enum value
        agree_type_map = {
            "source": AgreeType.SOURCE,
            "some": AgreeType.SOME,
            "all": AgreeType.ALL,
        }

        self.current_schema.agree_type = agree_type_map.get(agree_type_str)
        return True

    def visit_AnnAssign(self, node: "cst.AnnAssign") -> Optional[bool]:
        pos = self.get_metadata(metadata.PositionProvider, node).start
        attr: str | None = None
        value: str | None = None

        if len(self.stack) == 0:
            return False

        # maybe don't want this, but haven't encountered case where it isn't a Name()
        if not m.matches(node.target, m.Name()):
            return False

        # init current attr
        attr = cst.ensure_type(node.target, cst.Name).value
        self.current_attr = Attribute(name=attr, starting_line_number=pos.line)

        # Extract raw text from AST using module.code_for_node()
        if self.module:
            self.current_attr.raw_text = self.module.code_for_node(node)

        # start checking the leaves for name vals, if not then it'll be caught by
        # binary op / other child visitors
        annotation = node.annotation.annotation

        # set the empty array in the dict
        if m.matches(annotation, m.Name()):
            value = cst.ensure_type(annotation, cst.Name).value

        if attr is not None and value is not None:
            self.current_attr.types.append(value)

        # cause we may need to keep traversing if they weren't simple names
        return True

    def leave_AnnAssign(self, original_node: "cst.AnnAssign") -> None:
        if len(self.stack) == 0 or not self.current_attr or not self.current_schema:
            return

        self.current_schema.attributes.append(self.current_attr)
        self.current_attr = None

    @m.call_if_inside(m.AnnAssign())
    def visit_BinaryOperation(self, node: "cst.BinaryOperation") -> Optional[bool]:
        # find last entry in stack, and use that to keep appending annotations
        #
        if not self.current_attr:
            return False

        left = node.left
        right = node.right

        # TODO: figure out what we're going to do w/ operator?
        op = node.operator

        if m.matches(left, m.Name()):
            self.current_attr.types.append(cst.ensure_type(left, cst.Name).value)

        if m.matches(right, m.Name()):
            self.current_attr.types.append(cst.ensure_type(right, cst.Name).value)

        return True
