from collections import defaultdict
import os
from typing import DefaultDict
from agree import extract
from agree.schemas import AgreeSchema
from rich import print as pprint
from pathlib import Path


def main():
    # main func to extract from a file
    # will abstract this to loop over ALL manifested files that are set
    # for checking from config

    entities: DefaultDict[str, list[AgreeSchema]] = defaultdict(list)
    results_list: list[dict[str, list[AgreeSchema]]] = []

    # in theory this would be the root of repo we're checking
    root_dir_path = "./agree/examples/"
    root = Path(root_dir_path).resolve()

    for path in root.rglob("*.py"):
        abs_path = path.relative_to(root)
        with open(path) as f:
            source = f.read()
            source_entities = extract.extract(source, str(abs_path))
            results_list.append(source_entities)

    # should json serialize in this step, after mapping

    for per_file in results_list:
        for key, items in per_file.items():
            entities[key].extend(items)

    pprint(entities)


if __name__ == "__main__":
    main()
