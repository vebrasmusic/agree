from collections import defaultdict
from ast import literal_eval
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

        # Recursively parse all type nodes, including nested subscripts/unions.
        annotation = node.annotation.annotation
        self.current_attr.types.extend(self._parse_annotation_types(annotation))
        self.current_attr.types = self._dedupe_types(self.current_attr.types)

        # We fully parse the annotation in this method.
        return False

    def leave_AnnAssign(self, original_node: "cst.AnnAssign") -> None:
        if len(self.stack) == 0 or not self.current_attr or not self.current_schema:
            return

        self.current_schema.attributes.append(self.current_attr)
        self.current_attr = None

    def _parse_annotation_types(self, node: cst.BaseExpression) -> list[str]:
        if isinstance(node, cst.Name):
            if node.value in {"True", "False"}:
                return ["bool"]
            return [node.value]

        if isinstance(node, cst.Attribute):
            return [self._attribute_name(node)]

        if isinstance(node, cst.Subscript):
            return self._parse_subscript_types(node)

        if isinstance(node, cst.BinaryOperation) and isinstance(node.operator, cst.BitOr):
            return self._dedupe_types(
                self._parse_annotation_types(node.left)
                + self._parse_annotation_types(node.right)
            )

        if isinstance(node, cst.Tuple):
            out: list[str] = []
            for el in node.elements:
                if isinstance(el, cst.StarredElement):
                    out.extend(self._parse_annotation_types(el.value))
                else:
                    out.extend(self._parse_annotation_types(el.value))
            return self._dedupe_types(out)

        if isinstance(node, cst.List):
            out: list[str] = []
            for el in node.elements:
                if isinstance(el, cst.StarredElement):
                    out.extend(self._parse_annotation_types(el.value))
                else:
                    out.extend(self._parse_annotation_types(el.value))
            return self._dedupe_types(out)

        if isinstance(node, cst.SimpleString):
            try:
                value = literal_eval(node.value)
                return [self._literal_value_to_type_name(value)]
            except Exception:
                return ["str"]

        if isinstance(node, cst.Integer):
            return ["int"]

        if isinstance(node, cst.Float):
            return ["float"]

        if isinstance(node, cst.Imaginary):
            return ["complex"]

        if isinstance(node, cst.UnaryOperation):
            return self._parse_annotation_types(node.expression)

        return []

    def _parse_subscript_types(self, node: cst.Subscript) -> list[str]:
        container = self._type_name(node.value)
        args = self._subscript_args(node)
        lowered = container.lower()

        # Optional[T] is equivalent to T | None
        if lowered.endswith("optional"):
            out: list[str] = []
            for arg in args:
                out.extend(self._parse_annotation_types(arg))
            out.append("None")
            return self._dedupe_types(out)

        # Union[A, B] flattens into the union members.
        if lowered.endswith("union"):
            out: list[str] = []
            for arg in args:
                out.extend(self._parse_annotation_types(arg))
            return self._dedupe_types(out)

        # Annotated[T, ...] keeps only T for compatibility matching.
        if lowered.endswith("annotated"):
            if len(args) == 0:
                return []
            return self._parse_annotation_types(args[0])

        # Literal[...] is represented as enum-ish + primitive literal value types.
        if lowered.endswith("literal"):
            out = ["Literal"]
            for arg in args:
                out.extend(self._parse_annotation_types(arg))
            return self._dedupe_types(out)

        out: list[str] = []
        container_aliases = {
            "list": "list",
            "typing.list": "list",
            "sequence": "list",
            "typing.sequence": "list",
            "mutablesequence": "list",
            "typing.mutablesequence": "list",
            "iterable": "list",
            "typing.iterable": "list",
            "dict": "dict",
            "typing.dict": "dict",
            "mapping": "dict",
            "typing.mapping": "dict",
            "mutablemapping": "dict",
            "typing.mutablemapping": "dict",
            "tuple": "tuple",
            "typing.tuple": "tuple",
            "set": "set",
            "typing.set": "set",
            "frozenset": "set",
            "typing.frozenset": "set",
        }
        out.append(container_aliases.get(lowered, container))

        for arg in args:
            if isinstance(arg, cst.Ellipsis):
                continue
            out.extend(self._parse_annotation_types(arg))

        return self._dedupe_types(out)

    def _subscript_args(self, node: cst.Subscript) -> list[cst.BaseExpression]:
        args: list[cst.BaseExpression] = []
        for el in node.slice:
            if isinstance(el.slice, cst.Index):
                args.append(el.slice.value)
                continue
            if isinstance(el.slice, cst.Slice):
                if el.slice.lower is not None:
                    args.append(el.slice.lower)
                if el.slice.upper is not None:
                    args.append(el.slice.upper)
                if el.slice.step is not None:
                    args.append(el.slice.step)
        return args

    def _type_name(self, node: cst.BaseExpression) -> str:
        if isinstance(node, cst.Name):
            return node.value
        if isinstance(node, cst.Attribute):
            return self._attribute_name(node)
        if self.module:
            return self.module.code_for_node(node)
        return ""

    def _attribute_name(self, node: cst.Attribute) -> str:
        parts: list[str] = []
        value: cst.BaseExpression = node
        while isinstance(value, cst.Attribute):
            parts.append(value.attr.value)
            value = value.value
        if isinstance(value, cst.Name):
            parts.append(value.value)
        parts.reverse()
        return ".".join(parts)

    def _literal_value_to_type_name(self, value: object) -> str:
        if value is None:
            return "None"
        if isinstance(value, bool):
            return "bool"
        if isinstance(value, int):
            return "int"
        if isinstance(value, float):
            return "float"
        if isinstance(value, bytes):
            return "bytes"
        return "str"

    def _dedupe_types(self, values: list[str]) -> list[str]:
        seen: set[str] = set()
        out: list[str] = []
        for v in values:
            if v in seen:
                continue
            seen.add(v)
            out.append(v)
        return out
