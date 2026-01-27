from rich import print
import json


def flatten_to_str(lst, sep=","):
    return sep.join(str(item) for item in lst)


def compare(i: dict):
    for val in i.values():
        attrs: dict[str, set] = {}
        # val is a dict of all the things for a target
        for klass in val.values():
            for attr, typ in klass["fields"].items():
                typ = flatten_to_str(typ)
                if not attrs.get(attr):
                    attrs[attr] = set()
                attrs[attr].add(typ)

        print(attrs)
