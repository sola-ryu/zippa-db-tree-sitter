# zippa-db-tree-sitter

[![CI](https://github.com/sola-ryu/zippa-db-tree-sitter/actions/workflows/ci.yml/badge.svg)](https://github.com/sola-ryu/zippa-db-tree-sitter/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/zippa-db-tree-sitter?logo=rust)](https://crates.io/crates/zippa-db-tree-sitter)
[![License: MIT](https://img.shields.io/github/license/sola-ryu/zippa-db-tree-sitter)](LICENSE)

SQL grammars for [tree-sitter](https://tree-sitter.github.io/): a strict ANSI base plus four
dialect extensions (MySQL, MariaDB, PostgreSQL, SQLite), each compiled as its own parser, so
Postgres code is parsed as Postgres and MySQL as MySQL.

This is a narrow fork maintained for [zippa-db](https://github.com/Alanaktion/zippa-db), which
uses it for per-engine SQL syntax highlighting. It is **not** a general-purpose SQL grammar
project: only the four dialects zippa-db connects to are kept, and no new dialects will be
added. Upstream work on the other dialects continues at
[RelativelyUnknown/tree-sitter-sql-polyglot](https://github.com/RelativelyUnknown/tree-sitter-sql-polyglot).

## Fork history & attribution

- [DerekStride/tree-sitter-sql](https://github.com/DerekStride/tree-sitter-sql) — the original
  permissive SQL grammar this lineage started from.
- [RelativelyUnknown/tree-sitter-sql-polyglot](https://github.com/RelativelyUnknown/tree-sitter-sql-polyglot) —
  split that grammar into a strict ANSI base plus 22 independently compiled dialect extensions.
- This fork keeps the ANSI base and four of those dialects (MySQL, MariaDB, PostgreSQL, SQLite),
  drops the other eighteen, and adds two fixes zippa-db needs: MySQL `#` line comments
  (upstream issue #29) and SQLite `PRAGMA ... = ON` (upstream issue #30, fixed upstream in
  PR #31). The git history from upstream is kept, so upstream authors show up in the
  contributors list; [CODEOWNERS](.github/CODEOWNERS) lists who maintains this fork.
  `LICENSE` carries the upstream copyright notices.

## Install

```bash
cargo add zippa-db-tree-sitter --features postgres   # or --features full for all four
```

Only the dialects you enable get compiled. Each one also ships its own highlights query
(`HIGHLIGHTS_QUERY_POSTGRES` in Rust, `postgres.HIGHLIGHTS_QUERY` in Node): the base highlights
plus the dialect's own, minus any pattern that dialect's grammar can't compile, so it compiles
against that dialect's parser on its own.

```rust
use tree_sitter::Parser;

let mut parser = Parser::new();
let language = zippa_db_tree_sitter::LANGUAGE_POSTGRES;
parser
    .set_language(&language.into())
    .expect("Error loading Postgres parser");
let tree = parser
    .parse("SELECT id FROM users WHERE name ILIKE 'a%'", None)
    .unwrap();
assert!(!tree.root_node().has_error());
```

The Node, Python, Go, Swift and C/CMake bindings are still generated in-tree
(`node scripts/generate-bindings.js`) but are not published from this fork; the Rust crate is
the supported distribution.

## Dialects

| Dialect | Extends | Notable syntax |
|---|---|---|
| base | | ANSI SQL: `GROUPING SETS`, `OFFSET ... FETCH`, `WITHIN GROUP`, `GRANT`/`REVOKE` |
| postgres | base | `COPY`, `VACUUM`, `::` casts, `PARTITION OF`, row-level security policies |
| mysql | base | `ENGINE=`, index hints, `SHOW`, `LIMIT offset, count`, `@@` variables, `#` comments |
| mariadb | mysql | system-versioned tables, `RETURNING`, `INVISIBLE` columns |
| sqlite | base | `INSERT OR REPLACE`, `AUTOINCREMENT`, `INDEXED BY`, `PRAGMA ... = ON` |

A child dialect only adds what its engine adds; it gets the rest from its parent. How much of each
engine's syntax is covered, checked against SQLGlot, ANTLR, pglast and sqlfluff, is recorded in
`tools/coverage.json` (base + these four dialects only).

## Development

You need Node and the tree-sitter CLI 0.26.3 (`npm install -g tree-sitter-cli@0.26.3`).

```bash
npm install                  # unpacks the committed parsers
npm run generate             # regenerate the base parser after editing grammar/
npm run generate -- postgres # or a single dialect
npm run generate:all         # or everything (base + the four dialects)
npm run test:corpus          # base corpus tests
(cd postgres && npx tree-sitter test)  # a dialect's corpus tests
```

A base grammar change affects every dialect, so regenerate and test all of them. Generation is
cached by file hash; `npm run generate:force` skips the cache. Changing MySQL's grammar also
requires regenerating MariaDB, which extends it.

[CONTRIBUTING.md](CONTRIBUTING.md) covers the workflow and [AGENTS.md](AGENTS.md) the grammar
layout.

## Related

- [RelativelyUnknown/tree-sitter-sql-polyglot](https://github.com/RelativelyUnknown/tree-sitter-sql-polyglot), the upstream grammar (all 22 dialects)
- [DerekStride/tree-sitter-sql](https://github.com/DerekStride/tree-sitter-sql), the upstream grammar
- [takegue/tree-sitter-sql-bigquery](https://github.com/takegue/tree-sitter-sql-bigquery)
- [m-novikov/tree-sitter-sql](https://github.com/m-novikov/tree-sitter-sql)

## License

MIT. See [LICENSE](LICENSE).
