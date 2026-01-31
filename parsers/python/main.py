from collections import defaultdict
from typing import DefaultDict
from agree import extract
from agree.schemas import AgreeMultiMap, AgreeSchema
from pathlib import Path
import argparse


def main():
    # main func to extract from a file
    # will abstract this to loop over ALL manifested files that are set
    # for checking from config
    #
    parser = argparse.ArgumentParser()
    parser.add_argument("path")
    args = parser.parse_args()

    entities: DefaultDict[str, list[AgreeSchema]] = defaultdict(list)
    results_list: list[dict[str, list[AgreeSchema]]] = []

    # in theory this would be the root of repo we're checking
    # root_dir_path = "./agree/examples/"
    root = Path(args.path).resolve()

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

    multimap = AgreeMultiMap.model_validate(entities)
    print(multimap.model_dump_json())


if __name__ == "__main__":
    main()
