from collections import defaultdict
import inspect
from typing import DefaultDict
from agree import examples, extract
from agree.schemas import AgreeDto, AgreeEntity, AgreeSchema
from rich import print as pprint


def main():
    # main func to extract from a file
    # will abstract this to loop over ALL manifested files that are set
    # for checking from config

    entities: DefaultDict[str, list[AgreeSchema]] = defaultdict(list)
    results_list: list[dict[str, list[AgreeSchema]]] = []

    file_path = "./agree/examples.py"
    with open(file_path) as f:
        source = f.read()
        source_entities = extract.extract(source, file_path)
        results_list.append(source_entities)

    # should json serialize in this step, after mapping

    for per_file in results_list:
        for key, items in per_file.items():
            entities[key].extend(items)

    pprint(entities)


if __name__ == "__main__":
    main()
