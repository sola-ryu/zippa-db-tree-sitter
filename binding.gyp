{
    "targets": [
        {
            "target_name": "tree_sitter_sql_binding",
            "dependencies": [
                "<!(node -p \"require('node-addon-api').targets\"):node_addon_api_except",
            ],
            "include_dirs": ["src"],
            "sources": [
                "bindings/node/binding.cc",
                "src/parser.c",
                "src/scanner.c",
            ],
            "conditions": [
                ["OS!='win'", {
                    "cflags_c": [
                        "-std=c11",
                    ],
                }, {  # OS == "win"
                    "cflags_c": [
                      "/std:c11",
                      "/utf-8",
                    ],
                }],
            ],
        },
        {
            "target_name": "tree_sitter_sql_postgres_binding",
            "dependencies": [
                "<!(node -p \"require('node-addon-api').targets\"):node_addon_api_except",
            ],
            "include_dirs": ["postgres/src"],
            "sources": [
                "bindings/node/binding_postgres.cc",
                "postgres/src/parser.c",
                "postgres/src/scanner.c",
            ],
            "conditions": [
                ["OS!='win'", {
                    "cflags_c": [
                        "-std=c11",
                    ],
                }, {  # OS == "win"
                    "cflags_c": [
                      "/std:c11",
                      "/utf-8",
                    ],
                }],
            ],
        },
        {
            "target_name": "tree_sitter_sql_mysql_binding",
            "dependencies": [
                "<!(node -p \"require('node-addon-api').targets\"):node_addon_api_except",
            ],
            "include_dirs": ["mysql/src"],
            "sources": [
                "bindings/node/binding_mysql.cc",
                "mysql/src/parser.c",
                "mysql/src/scanner.c",
            ],
            "conditions": [
                ["OS!='win'", {
                    "cflags_c": [
                        "-std=c11",
                    ],
                }, {  # OS == "win"
                    "cflags_c": [
                      "/std:c11",
                      "/utf-8",
                    ],
                }],
            ],
        },
        {
            "target_name": "tree_sitter_sql_mariadb_binding",
            "dependencies": [
                "<!(node -p \"require('node-addon-api').targets\"):node_addon_api_except",
            ],
            "include_dirs": ["mariadb/src"],
            "sources": [
                "bindings/node/binding_mariadb.cc",
                "mariadb/src/parser.c",
                "mariadb/src/scanner.c",
            ],
            "conditions": [
                ["OS!='win'", {
                    "cflags_c": [
                        "-std=c11",
                    ],
                }, {  # OS == "win"
                    "cflags_c": [
                      "/std:c11",
                      "/utf-8",
                    ],
                }],
            ],
        },
        {
            "target_name": "tree_sitter_sql_sqlite_binding",
            "dependencies": [
                "<!(node -p \"require('node-addon-api').targets\"):node_addon_api_except",
            ],
            "include_dirs": ["sqlite/src"],
            "sources": [
                "bindings/node/binding_sqlite.cc",
                "sqlite/src/parser.c",
                "sqlite/src/scanner.c",
            ],
            "conditions": [
                ["OS!='win'", {
                    "cflags_c": [
                        "-std=c11",
                    ],
                }, {  # OS == "win"
                    "cflags_c": [
                      "/std:c11",
                      "/utf-8",
                    ],
                }],
            ],
        }
    ]
}
