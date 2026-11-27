"""Tree-sitter Grammar for SQL"""

import importlib
from importlib.resources import files as _files

from ._binding import language

# name -> extension module holding it, for the lazy __getattr__ below.
_DIALECT_MODULES = {
    "language_postgres": "_binding_postgres",
    "language_mysql": "_binding_mysql",
    "language_mariadb": "_binding_mariadb",
    "language_sqlite": "_binding_sqlite",
}


def _get_query(name, file):
    query = _files(f"{__package__}.queries") / file
    globals()[name] = query.read_text()
    return globals()[name]


def __getattr__(name):
    if name in _DIALECT_MODULES:
        module = importlib.import_module(f".{_DIALECT_MODULES[name]}", __package__)
        fn = getattr(module, name)
        globals()[name] = fn
        return fn

    # NOTE: uncomment these to include any queries that this grammar contains:

    if name == "HIGHLIGHTS_QUERY":
        return _get_query("HIGHLIGHTS_QUERY", "highlights.scm")
    # A dialect's standalone highlights (see scripts/bundle-highlights.js);
    # the base HIGHLIGHTS_QUERY does not compile against a dialect.
    if name.startswith("HIGHLIGHTS_QUERY_"):
        dialect = name[len("HIGHLIGHTS_QUERY_"):].lower()
        if f"language_{dialect}" in _DIALECT_MODULES:
            return _get_query(name, f"highlights_{dialect}.scm")
    # if name == "INJECTIONS_QUERY":
    #     return _get_query("INJECTIONS_QUERY", "injections.scm")
    # if name == "LOCALS_QUERY":
    #     return _get_query("LOCALS_QUERY", "locals.scm")
    # if name == "TAGS_QUERY":
    #     return _get_query("TAGS_QUERY", "tags.scm")

    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")


__all__ = [
    "language",
    "language_postgres",
    "language_mysql",
    "language_mariadb",
    "language_sqlite",
    "HIGHLIGHTS_QUERY",
    "HIGHLIGHTS_QUERY_POSTGRES",
    "HIGHLIGHTS_QUERY_MYSQL",
    "HIGHLIGHTS_QUERY_MARIADB",
    "HIGHLIGHTS_QUERY_SQLITE",
    # "INJECTIONS_QUERY",
    # "LOCALS_QUERY",
    # "TAGS_QUERY",
]


def __dir__():
    return sorted(__all__ + [
        "__all__", "__builtins__", "__cached__", "__doc__", "__file__",
        "__loader__", "__name__", "__package__", "__path__", "__spec__",
    ])
