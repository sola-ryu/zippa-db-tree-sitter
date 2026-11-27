use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn out_dir() -> PathBuf {
    PathBuf::from(env::var("OUT_DIR").unwrap())
}

/// Decompresses the committed `.br` blob into OUT_DIR (`cargo publish`
/// forbids build scripts from writing back into the source tree).
fn inflate(src_dir: &Path, ident: &str, file: &str) -> PathBuf {
    let blob_path = src_dir.join(format!("{file}.br"));
    println!("cargo:rerun-if-changed={}", blob_path.display());

    let compressed = fs::read(&blob_path).unwrap_or_else(|e| {
        panic!("missing {}: {e} (run `node scripts/compress-parsers.js`)", blob_path.display())
    });

    let mut out = Vec::new();
    brotli::BrotliDecompress(&mut compressed.as_slice(), &mut out)
        .unwrap_or_else(|e| panic!("failed to inflate {}: {e}", blob_path.display()));

    let out_path = out_dir().join(format!("{ident}_{file}"));
    fs::write(&out_path, out).unwrap_or_else(|e| panic!("failed to write {}: {e}", out_path.display()));
    out_path
}

/// lib.rs `include_str!`s each enabled dialect's highlights.bundled.scm. A
/// published crate ships them; a git checkout has to build them, which takes
/// Node (scripts/bundle-highlights.js, the same step inflate-parsers.js runs).
fn bundle_highlights(dir: &str) {
    let bundle = Path::new(dir).join("queries").join("highlights.bundled.scm");
    println!("cargo:rerun-if-changed={}", bundle.display());
    if bundle.exists() {
        return;
    }
    let status = std::process::Command::new("node")
        .args(["scripts/bundle-highlights.js", dir])
        .status();
    if !matches!(status, Ok(s) if s.success()) || !bundle.exists() {
        panic!(
            "missing {} and could not build it: run `node scripts/inflate-parsers.js` (needs Node)",
            bundle.display()
        );
    }
}

fn compile(name: &str, ident: &str, src_dir: &Path) {
    let mut c_config = cc::Build::new();
    c_config.std("c11").include(src_dir);

    #[cfg(target_env = "msvc")]
    c_config.flag("-utf-8");

    if std::env::var("TARGET").unwrap() == "wasm32-unknown-unknown" {
        let Ok(wasm_headers) = std::env::var("DEP_TREE_SITTER_LANGUAGE_WASM_HEADERS") else {
            panic!("Environment variable DEP_TREE_SITTER_LANGUAGE_WASM_HEADERS must be set by the language crate");
        };
        let Ok(wasm_src) =
            std::env::var("DEP_TREE_SITTER_LANGUAGE_WASM_SRC").map(std::path::PathBuf::from)
        else {
            panic!("Environment variable DEP_TREE_SITTER_LANGUAGE_WASM_SRC must be set by the language crate");
        };

        c_config.include(&wasm_headers);
        c_config.files([
            wasm_src.join("stdio.c"),
            wasm_src.join("stdlib.c"),
            wasm_src.join("string.c"),
        ]);
    }

    let parser_path = inflate(src_dir, ident, "parser.c");
    c_config.file(&parser_path);

    inflate(src_dir, ident, "node-types.json");

    let scanner_path = src_dir.join("scanner.c");
    if scanner_path.exists() {
        c_config.file(&scanner_path);
        println!("cargo:rerun-if-changed={}", scanner_path.to_str().unwrap());
    }

    c_config.compile(name);
}

fn main() {
    compile("tree-sitter-sql", "base", "src".as_ref());
    if env::var("CARGO_FEATURE_POSTGRES").is_ok() {
        compile("tree-sitter-sql-postgres", "postgres", "postgres/src".as_ref());
        bundle_highlights("postgres");
    }
    if env::var("CARGO_FEATURE_MYSQL").is_ok() {
        compile("tree-sitter-sql-mysql", "mysql", "mysql/src".as_ref());
        bundle_highlights("mysql");
    }
    if env::var("CARGO_FEATURE_MARIADB").is_ok() {
        compile("tree-sitter-sql-mariadb", "mariadb", "mariadb/src".as_ref());
        bundle_highlights("mariadb");
    }
    if env::var("CARGO_FEATURE_SQLITE").is_ok() {
        compile("tree-sitter-sql-sqlite", "sqlite", "sqlite/src".as_ref());
        bundle_highlights("sqlite");
    }

    println!("cargo:rustc-check-cfg=cfg(with_highlights_query)");
    if !"queries/highlights.scm".is_empty() && std::path::Path::new("queries/highlights.scm").exists() {
        println!("cargo:rustc-cfg=with_highlights_query");
    }
    println!("cargo:rustc-check-cfg=cfg(with_injections_query)");
    if !"queries/injections.scm".is_empty() && std::path::Path::new("queries/injections.scm").exists() {
        println!("cargo:rustc-cfg=with_injections_query");
    }
    println!("cargo:rustc-check-cfg=cfg(with_locals_query)");
    if !"queries/locals.scm".is_empty() && std::path::Path::new("queries/locals.scm").exists() {
        println!("cargo:rustc-cfg=with_locals_query");
    }
    println!("cargo:rustc-check-cfg=cfg(with_tags_query)");
    if !"queries/tags.scm".is_empty() && std::path::Path::new("queries/tags.scm").exists() {
        println!("cargo:rustc-cfg=with_tags_query");
    }
}
