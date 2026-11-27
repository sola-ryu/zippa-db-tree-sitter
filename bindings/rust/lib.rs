//! This crate provides Sql language support for the [tree-sitter][] parsing library,
//! plus every independently compiled dialect extension (see the `LANGUAGE_*` constants).
//!
//! Typically, you will use the [LANGUAGE][] constant to add this language to a
//! tree-sitter [Parser][], and then use the parser to parse some code:
//!
//! ```
//! let code = r#"
//! "#;
//! let mut parser = tree_sitter::Parser::new();
//! let language = zippa_db_tree_sitter::LANGUAGE;
//! parser
//!     .set_language(&language.into())
//!     .expect("Error loading Sql parser");
//! let tree = parser.parse(code, None).unwrap();
//! assert!(!tree.root_node().has_error());
//! ```
//!
//! [Parser]: https://docs.rs/tree-sitter/*/tree_sitter/struct.Parser.html
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_sql() -> *const ();
    #[cfg(feature = "postgres")]
    fn tree_sitter_postgres_sql() -> *const ();
    #[cfg(feature = "mysql")]
    fn tree_sitter_mysql_sql() -> *const ();
    #[cfg(feature = "mariadb")]
    fn tree_sitter_mariadb_sql() -> *const ();
    #[cfg(feature = "sqlite")]
    fn tree_sitter_sqlite_sql() -> *const ();
}

/// The tree-sitter [`LanguageFn`][LanguageFn] for this grammar.
///
/// [LanguageFn]: https://docs.rs/tree-sitter-language/*/tree_sitter_language/struct.LanguageFn.html
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_sql) };

/// The content of the [`node-types.json`][] file for this grammar.
///
/// [`node-types.json`]: https://tree-sitter.github.io/tree-sitter/using-parsers#static-node-types
pub const NODE_TYPES: &str = include_str!(concat!(env!("OUT_DIR"), "/base_node-types.json"));

pub const HIGHLIGHTS_QUERY: &str = include_str!("../../queries/highlights.scm");

#[cfg(feature = "postgres")]
/// The tree-sitter [`LanguageFn`][LanguageFn] for the postgres_sql dialect.
pub const LANGUAGE_POSTGRES: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_postgres_sql) };

#[cfg(feature = "postgres")]
/// The content of the `node-types.json` file for the postgres_sql dialect.
pub const NODE_TYPES_POSTGRES: &str = include_str!(concat!(env!("OUT_DIR"), "/postgres_node-types.json"));

#[cfg(feature = "postgres")]
/// The syntax highlighting query for the postgres_sql dialect: the base
/// highlights plus the dialect's own, minus any pattern this dialect's grammar
/// can't compile. [`HIGHLIGHTS_QUERY`] does not compile against a dialect.
pub const HIGHLIGHTS_QUERY_POSTGRES: &str = include_str!("../../postgres/queries/highlights.bundled.scm");

#[cfg(feature = "mysql")]
/// The tree-sitter [`LanguageFn`][LanguageFn] for the mysql_sql dialect.
pub const LANGUAGE_MYSQL: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_mysql_sql) };

#[cfg(feature = "mysql")]
/// The content of the `node-types.json` file for the mysql_sql dialect.
pub const NODE_TYPES_MYSQL: &str = include_str!(concat!(env!("OUT_DIR"), "/mysql_node-types.json"));

#[cfg(feature = "mysql")]
/// The syntax highlighting query for the mysql_sql dialect: the base
/// highlights plus the dialect's own, minus any pattern this dialect's grammar
/// can't compile. [`HIGHLIGHTS_QUERY`] does not compile against a dialect.
pub const HIGHLIGHTS_QUERY_MYSQL: &str = include_str!("../../mysql/queries/highlights.bundled.scm");

#[cfg(feature = "mariadb")]
/// The tree-sitter [`LanguageFn`][LanguageFn] for the mariadb_sql dialect.
pub const LANGUAGE_MARIADB: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_mariadb_sql) };

#[cfg(feature = "mariadb")]
/// The content of the `node-types.json` file for the mariadb_sql dialect.
pub const NODE_TYPES_MARIADB: &str = include_str!(concat!(env!("OUT_DIR"), "/mariadb_node-types.json"));

#[cfg(feature = "mariadb")]
/// The syntax highlighting query for the mariadb_sql dialect: the base
/// highlights plus the dialect's own, minus any pattern this dialect's grammar
/// can't compile. [`HIGHLIGHTS_QUERY`] does not compile against a dialect.
pub const HIGHLIGHTS_QUERY_MARIADB: &str = include_str!("../../mariadb/queries/highlights.bundled.scm");

#[cfg(feature = "sqlite")]
/// The tree-sitter [`LanguageFn`][LanguageFn] for the sqlite_sql dialect.
pub const LANGUAGE_SQLITE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_sqlite_sql) };

#[cfg(feature = "sqlite")]
/// The content of the `node-types.json` file for the sqlite_sql dialect.
pub const NODE_TYPES_SQLITE: &str = include_str!(concat!(env!("OUT_DIR"), "/sqlite_node-types.json"));

#[cfg(feature = "sqlite")]
/// The syntax highlighting query for the sqlite_sql dialect: the base
/// highlights plus the dialect's own, minus any pattern this dialect's grammar
/// can't compile. [`HIGHLIGHTS_QUERY`] does not compile against a dialect.
pub const HIGHLIGHTS_QUERY_SQLITE: &str = include_str!("../../sqlite/queries/highlights.bundled.scm");

#[cfg(test)]
mod tests {
    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading Sql parser");
    }

    #[test]
    fn test_highlights_query_compiles() {
        tree_sitter::Query::new(&super::LANGUAGE.into(), super::HIGHLIGHTS_QUERY)
            .expect("Sql highlights query does not compile");
    }

    #[cfg(feature = "postgres")]
    #[test]
    fn test_can_load_postgres_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE_POSTGRES.into())
            .expect("Error loading postgres_sql parser");
    }

    #[cfg(feature = "postgres")]
    #[test]
    fn test_postgres_highlights_query_compiles() {
        tree_sitter::Query::new(&super::LANGUAGE_POSTGRES.into(), super::HIGHLIGHTS_QUERY_POSTGRES)
            .expect("postgres_sql highlights query does not compile");
    }

    #[cfg(feature = "mysql")]
    #[test]
    fn test_can_load_mysql_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE_MYSQL.into())
            .expect("Error loading mysql_sql parser");
    }

    #[cfg(feature = "mysql")]
    #[test]
    fn test_mysql_highlights_query_compiles() {
        tree_sitter::Query::new(&super::LANGUAGE_MYSQL.into(), super::HIGHLIGHTS_QUERY_MYSQL)
            .expect("mysql_sql highlights query does not compile");
    }

    #[cfg(feature = "mariadb")]
    #[test]
    fn test_can_load_mariadb_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE_MARIADB.into())
            .expect("Error loading mariadb_sql parser");
    }

    #[cfg(feature = "mariadb")]
    #[test]
    fn test_mariadb_highlights_query_compiles() {
        tree_sitter::Query::new(&super::LANGUAGE_MARIADB.into(), super::HIGHLIGHTS_QUERY_MARIADB)
            .expect("mariadb_sql highlights query does not compile");
    }

    #[cfg(feature = "sqlite")]
    #[test]
    fn test_can_load_sqlite_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE_SQLITE.into())
            .expect("Error loading sqlite_sql parser");
    }

    #[cfg(feature = "sqlite")]
    #[test]
    fn test_sqlite_highlights_query_compiles() {
        tree_sitter::Query::new(&super::LANGUAGE_SQLITE.into(), super::HIGHLIGHTS_QUERY_SQLITE)
            .expect("sqlite_sql highlights query does not compile");
    }
}
