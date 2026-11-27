// swift-tools-version:5.3
import PackageDescription

let package = Package(
    name: "TreeSitterSql",
    products: [
        .library(name: "TreeSitterSql", targets: ["TreeSitterSql"]),
        .library(name: "TreeSitterSqlPostgres", targets: ["TreeSitterSqlPostgres"]),
        .library(name: "TreeSitterSqlMysql", targets: ["TreeSitterSqlMysql"]),
        .library(name: "TreeSitterSqlMariadb", targets: ["TreeSitterSqlMariadb"]),
        .library(name: "TreeSitterSqlSqlite", targets: ["TreeSitterSqlSqlite"]),
    ],
    dependencies: [
        .package(name: "SwiftTreeSitter", url: "https://github.com/tree-sitter/swift-tree-sitter", from: "0.8.0"),
    ],
    targets: [
        .target(
            name: "TreeSitterSql",
            dependencies: [],
            path: ".",
            sources: [
                "src/parser.c",
                "src/scanner.c"
            ],
            resources: [
                .copy("queries")
            ],
            publicHeadersPath: "bindings/swift/TreeSitterSql",
            cSettings: [.headerSearchPath("src")]
        ),
        .target(
            name: "TreeSitterSqlPostgres",
            dependencies: [],
            path: ".",
            sources: [
                "postgres/src/parser.c",
                "postgres/src/scanner.c"
            ],
            resources: [
                .copy("postgres/queries")
            ],
            publicHeadersPath: "bindings/swift/TreeSitterSqlPostgres",
            cSettings: [.headerSearchPath("postgres/src")]
        ),
        .target(
            name: "TreeSitterSqlMysql",
            dependencies: [],
            path: ".",
            sources: [
                "mysql/src/parser.c",
                "mysql/src/scanner.c"
            ],
            resources: [
                .copy("mysql/queries")
            ],
            publicHeadersPath: "bindings/swift/TreeSitterSqlMysql",
            cSettings: [.headerSearchPath("mysql/src")]
        ),
        .target(
            name: "TreeSitterSqlMariadb",
            dependencies: [],
            path: ".",
            sources: [
                "mariadb/src/parser.c",
                "mariadb/src/scanner.c"
            ],
            resources: [
                .copy("mariadb/queries")
            ],
            publicHeadersPath: "bindings/swift/TreeSitterSqlMariadb",
            cSettings: [.headerSearchPath("mariadb/src")]
        ),
        .target(
            name: "TreeSitterSqlSqlite",
            dependencies: [],
            path: ".",
            sources: [
                "sqlite/src/parser.c",
                "sqlite/src/scanner.c"
            ],
            resources: [
                .copy("sqlite/queries")
            ],
            publicHeadersPath: "bindings/swift/TreeSitterSqlSqlite",
            cSettings: [.headerSearchPath("sqlite/src")]
        ),
        .testTarget(
            name: "TreeSitterSqlTests",
            dependencies: [
                "SwiftTreeSitter",
                "TreeSitterSql",
            ],
            path: "bindings/swift/TreeSitterSqlTests"
        ),
        .testTarget(
            name: "TreeSitterSqlPostgresTests",
            dependencies: [
                "SwiftTreeSitter",
                "TreeSitterSqlPostgres",
            ],
            path: "bindings/swift/TreeSitterSqlPostgresTests"
        ),
        .testTarget(
            name: "TreeSitterSqlMysqlTests",
            dependencies: [
                "SwiftTreeSitter",
                "TreeSitterSqlMysql",
            ],
            path: "bindings/swift/TreeSitterSqlMysqlTests"
        ),
        .testTarget(
            name: "TreeSitterSqlMariadbTests",
            dependencies: [
                "SwiftTreeSitter",
                "TreeSitterSqlMariadb",
            ],
            path: "bindings/swift/TreeSitterSqlMariadbTests"
        ),
        .testTarget(
            name: "TreeSitterSqlSqliteTests",
            dependencies: [
                "SwiftTreeSitter",
                "TreeSitterSqlSqlite",
            ],
            path: "bindings/swift/TreeSitterSqlSqliteTests"
        ),
    ],
    cLanguageStandard: .c11
)
