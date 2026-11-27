from typing import Final
from typing_extensions import CapsuleType

HIGHLIGHTS_QUERY: Final[str] | None
"""The syntax highlighting query for this grammar."""

INJECTIONS_QUERY: Final[str] | None
"""The language injection query for this grammar."""

LOCALS_QUERY: Final[str] | None
"""The local variable query for this grammar."""

TAGS_QUERY: Final[str] | None
"""The symbol tagging query for this grammar."""

HIGHLIGHTS_QUERY_POSTGRES: Final[str]
"""The syntax highlighting query for the postgres_sql dialect."""

HIGHLIGHTS_QUERY_MYSQL: Final[str]
"""The syntax highlighting query for the mysql_sql dialect."""

HIGHLIGHTS_QUERY_MARIADB: Final[str]
"""The syntax highlighting query for the mariadb_sql dialect."""

HIGHLIGHTS_QUERY_SQLITE: Final[str]
"""The syntax highlighting query for the sqlite_sql dialect."""

def language() -> CapsuleType:
    """The tree-sitter language function for this grammar."""

def language_postgres() -> CapsuleType:
    """The tree-sitter language function for the postgres_sql dialect."""

def language_mysql() -> CapsuleType:
    """The tree-sitter language function for the mysql_sql dialect."""

def language_mariadb() -> CapsuleType:
    """The tree-sitter language function for the mariadb_sql dialect."""

def language_sqlite() -> CapsuleType:
    """The tree-sitter language function for the sqlite_sql dialect."""
