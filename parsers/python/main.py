import inspect
from agree import examples, extract


def main():
    source = inspect.getsource(examples)
    extract.extract(source)


if __name__ == "__main__":
    main()
