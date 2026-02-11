from collections import defaultdict
from typing import DefaultDict
from agree import extract
from agree.schemas import Dto, Schema
from pathlib import Path
import argparse


def main():
    # main func to extract from a file
    # will abstract this to loop over ALL manifested files that are set
    # for checking from config
    #
    parser = argparse.ArgumentParser()
    parser.add_argument("path")
    parser.add_argument("--glob", default="**/*.py")
    parser.add_argument("--exclude-dir", action="append", default=[])
    args = parser.parse_args()

    entities: DefaultDict[str, list[Schema]] = defaultdict(list)
    results_list: list[DefaultDict[str, list[Schema]]] = []

    # in theory this would be the root of repo we're checking
    # root_dir_path = "./agree/examples/"
    root = Path(args.path).resolve()

    exclude_dirs = []
    for entry in args.exclude_dir:
        entry = entry.strip().strip("/\\")
        if entry:
            exclude_dirs.append(entry)

    def is_excluded(path: Path) -> bool:
        try:
            rel = path.relative_to(root)
        except ValueError:
            rel = path
        rel_posix = rel.as_posix()
        for ex in exclude_dirs:
            if "/" in ex:
                if rel_posix == ex or rel_posix.startswith(ex + "/"):
                    return True
            else:
                if ex in rel.parts:
                    return True
        return False

    for path in root.glob(args.glob):
        if not path.is_file():
            continue
        if is_excluded(path):
            continue
        abs_path = path.relative_to(root)
        with open(path) as f:
            source = f.read()
            source_entities = extract.extract(source, str(abs_path))
            results_list.append(source_entities)

    # instead don't consolidate till all at once in core
    dto = Dto(multi_maps=results_list)
    print(dto.model_dump_json())


if __name__ == "__main__":
    main()
