from typing import Optional, Tuple
import libcst as cst
from libcst.display import dump
import libcst.matchers as m
from pydantic import BaseModel
from rich import print as pprint


# only look for simple statement > ann assign
# that will work for simple pydantic schemas
def extract(source: str):
    source_tree = cst.parse_module(source)
    matcher = FindAgreeBlockMatcher()

    # print((source_tree))
    source_tree.visit(matcher)

    pprint(matcher.attributes)
    # print(source_tree)


class AgreeType(BaseModel):
    """
    ds that gathers info about each 'type' and will get converted into json
    """

    type_name: str


class FindAgreeBlockMatcher(m.MatcherDecoratableVisitor):
    def __init__(self) -> None:
        super().__init__()
        self.stack: list[str] = []
        self.interim: list[str] = []
        self.attributes: dict[str, dict[str, list[str]]] = {}
        """
        {
            'Event': {
                'id': [int, None]
            }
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
        self.stack.append(node.name.value)
        self.attributes[node.name.value] = {}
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

    def visit_AnnAssign(self, node: "cst.AnnAssign") -> Optional[bool]:
        attr: str | None = None
        value: str | None = None

        if len(self.stack) == 0:
            return False

        # print("New ann assign reached")
        # print(node)

        # maybe don't want this, but haven't encountered case where it isn't a Name()
        if not m.matches(node.target, m.Name()):
            return False

        attr = cst.ensure_type(node.target, cst.Name).value
        annotation = node.annotation.annotation

        # set the empty array in the dict
        if not self.attributes[self.stack[-1]].get(attr):
            self.attributes[self.stack[-1]][attr] = []

        if m.matches(annotation, m.Name()):
            value = cst.ensure_type(annotation, cst.Name).value

        if attr is not None and value is not None:
            self.attributes[self.stack[-1]][attr].append(value)

        self.stack.append(attr)

        # cause we may need to keep traversing if they weren't simple names
        return True

    def leave_AnnAssign(self, original_node: "cst.AnnAssign") -> None:
        if len(self.stack) == 0:
            return

        self.stack.pop()

    @m.call_if_inside(m.AnnAssign())
    def visit_BinaryOperation(self, node: "cst.BinaryOperation") -> Optional[bool]:
        # find last entry in stack, and use that to keep appending annotations

        left = node.left
        right = node.right

        # TODO: figure out what we're going to do w/ operator?
        op = node.operator

        if m.matches(left, m.Name()):
            self.attributes[self.stack[-2]][self.stack[-1]].append(
                cst.ensure_type(left, cst.Name).value
            )

        if m.matches(right, m.Name()):
            self.attributes[self.stack[-2]][self.stack[-1]].append(
                cst.ensure_type(right, cst.Name).value
            )

        return True

        # if m.matches(annotation, m.BinaryOperation()):
        #     annotation = cst.ensure_type(annotation, cst.BinaryOperation)
        #     left = annotation.left
        #     right = annotation.right
        #
        #     # TODO: figure out what we're going to do w/ operator?
        #     op = annotation.operator
        #
        #     if m.matches(left, m.Name()):
        #         value.append(cst.ensure_type(left, cst.Name).value)
        #
        #     if m.matches(right, m.Name()):
        #         value.append(cst.ensure_type(right, cst.Name).value)
        #
        #     while m.matches(left, m.BinaryOperation()):
        #         left = cst.ensure_type(left, cst.BinaryOperation).left
