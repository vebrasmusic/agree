import inspect
from agree import examples, extract
from agree.schemas import AgreeDto, AgreeEntity


def main():
    # main func to extract from a file
    # will abstract this to loop over ALL manifested files that are set
    # for checking from config

    entities: list[AgreeEntity] = []

    file_path = "./agree/examples.py"
    with open(file_path) as f:
        source = f.read()
        entities.extend(extract.extract(source))


if __name__ == "__main__":
    main()
