use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileNode {
    pub name: String,
    pub path: String, // Relative path from repository root
    pub is_dir: bool,
    pub is_code: bool,
    pub loc: u64,
    pub size: u64,
    pub language: Option<String>,
    pub category: String,
    pub color: String,
    pub children: Vec<FileNode>,
    pub files_count: u64,
    pub dirs_count: u64,
    pub commit_count: u32,
    pub last_modified_ts: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageStat {
    pub name: String,
    pub color: String,
    pub loc: u64,
    pub size: u64,
    pub files_count: u64,
    pub loc_percentage: f64,
    pub size_percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryStat {
    pub name: String,
    pub color: String,
    pub loc: u64,
    pub size: u64,
    pub files_count: u64,
    pub loc_percentage: f64,
    pub size_percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub repo_name: String,
    pub repo_path: String,
    pub root: FileNode,
    pub total_loc: u64,
    pub total_size: u64,
    pub total_files: u64,
    pub total_dirs: u64,
    pub languages: Vec<LanguageStat>,
    pub categories: Vec<CategoryStat>,
    pub scan_time_ms: u64,
}

struct LanguageMeta {
    name: &'static str,
    category: &'static str,
    color: &'static str,
    is_code: bool,
}

fn get_language_meta(filename: &str) -> LanguageMeta {
    let lower_name = filename.to_lowercase();

    // Check exact filenames first
    match lower_name.as_str() {
        "makefile" | "gnumakefile" | "kbuild" | "rakefile" => {
            return LanguageMeta {
                name: "Makefile",
                category: "Code",
                color: "#427819",
                is_code: true,
            }
        }
        "dockerfile" | "containerfile" => {
            return LanguageMeta {
                name: "Dockerfile",
                category: "Config",
                color: "#384d54",
                is_code: true,
            }
        }
        "cmakelists.txt" => {
            return LanguageMeta {
                name: "CMake",
                category: "Code",
                color: "#DA3434",
                is_code: true,
            }
        }
        "jenkinsfile" => {
            return LanguageMeta {
                name: "Groovy",
                category: "Code",
                color: "#4298b8",
                is_code: true,
            }
        }
        "vagrantfile" | "gemfile" => {
            return LanguageMeta {
                name: "Ruby",
                category: "Code",
                color: "#701516",
                is_code: true,
            }
        }
        "earthfile" => {
            return LanguageMeta {
                name: "Earthly",
                category: "Code",
                color: "#2ea44f",
                is_code: true,
            }
        }
        "procfile" => {
            return LanguageMeta {
                name: "Procfile",
                category: "Config",
                color: "#6b4fbb",
                is_code: false,
            }
        }
        "brewfile" => {
            return LanguageMeta {
                name: "Homebrew",
                category: "Config",
                color: "#f1ad23",
                is_code: false,
            }
        }
        "cargo.lock" | "package-lock.json" | "yarn.lock" | "pnpm-lock.yaml" | "gemfile.lock"
        | "composer.lock" | "bun.lockb" | "flake.lock" | "pipfile.lock" | "mix.lock"
        | "rebar.lock" => {
            return LanguageMeta {
                name: "Lockfile",
                category: "Other",
                color: "#6e7681",
                is_code: false,
            }
        }
        ".gitignore" | ".gitattributes" | ".gitmodules" | ".gitkeep" | ".gitconfig" => {
            return LanguageMeta {
                name: "Git",
                category: "Other",
                color: "#f05032",
                is_code: false,
            }
        }
        ".editorconfig" | ".prettierrc" | ".eslintrc" | ".babelrc" | ".npmrc" | ".nvmrc" => {
            return LanguageMeta {
                name: "Config",
                category: "Config",
                color: "#d1d5db",
                is_code: false,
            }
        }
        "license" | "license.md" | "license.txt" | "copying" | "codeowners" | "authors"
        | "contributors" => {
            return LanguageMeta {
                name: "Documentation",
                category: "Docs",
                color: "#6a737d",
                is_code: false,
            }
        }
        _ => {}
    }

    let ext = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        // C
        "c" | "h" | "i" => LanguageMeta {
            name: "C",
            category: "Code",
            color: "#555555",
            is_code: true,
        },
        // C++
        "cpp" | "cxx" | "cc" | "hpp" | "hxx" | "hh" | "c++" | "h++" | "inl" | "ipp" | "tpp" => {
            LanguageMeta {
                name: "C++",
                category: "Code",
                color: "#f34b7d",
                is_code: true,
            }
        }
        // Rust
        "rs" => LanguageMeta {
            name: "Rust",
            category: "Code",
            color: "#dea584",
            is_code: true,
        },
        // Zig
        "zig" | "zon" => LanguageMeta {
            name: "Zig",
            category: "Code",
            color: "#ec915c",
            is_code: true,
        },
        // D
        "d" | "di" => LanguageMeta {
            name: "D",
            category: "Code",
            color: "#ba595e",
            is_code: true,
        },
        // Nim
        "nim" | "nims" | "nimble" => LanguageMeta {
            name: "Nim",
            category: "Code",
            color: "#ffc200",
            is_code: true,
        },
        // Go
        "go" => LanguageMeta {
            name: "Go",
            category: "Code",
            color: "#00ADD8",
            is_code: true,
        },
        // Assembly
        "s" | "asm" | "nasm" | "inc" => LanguageMeta {
            name: "Assembly",
            category: "Code",
            color: "#6E4C13",
            is_code: true,
        },
        // Fortran
        "f" | "for" | "f90" | "f95" | "f03" | "f08" => LanguageMeta {
            name: "Fortran",
            category: "Code",
            color: "#4d41b1",
            is_code: true,
        },
        // Ada
        "adb" | "ads" => LanguageMeta {
            name: "Ada",
            category: "Code",
            color: "#02f88c",
            is_code: true,
        },
        // V
        "vsh" => LanguageMeta {
            name: "V",
            category: "Code",
            color: "#4f87c4",
            is_code: true,
        },
        // Odin
        "odin" => LanguageMeta {
            name: "Odin",
            category: "Code",
            color: "#60a5fa",
            is_code: true,
        },
        // Pascal / Delphi
        "pas" | "dpr" => LanguageMeta {
            name: "Pascal",
            category: "Code",
            color: "#E3F171",
            is_code: true,
        },
        // TypeScript
        "ts" | "mts" | "cts" => LanguageMeta {
            name: "TypeScript",
            category: "Code",
            color: "#3178c6",
            is_code: true,
        },
        "tsx" => LanguageMeta {
            name: "TypeScript JSX",
            category: "Code",
            color: "#2b7489",
            is_code: true,
        },
        // JavaScript
        "js" | "mjs" | "cjs" => LanguageMeta {
            name: "JavaScript",
            category: "Code",
            color: "#f1e05a",
            is_code: true,
        },
        "jsx" => LanguageMeta {
            name: "JavaScript JSX",
            category: "Code",
            color: "#e39a2b",
            is_code: true,
        },
        // Web Components & Frameworks
        "vue" => LanguageMeta {
            name: "Vue",
            category: "Code",
            color: "#41b883",
            is_code: true,
        },
        "svelte" => LanguageMeta {
            name: "Svelte",
            category: "Code",
            color: "#ff3e00",
            is_code: true,
        },
        "astro" => LanguageMeta {
            name: "Astro",
            category: "Code",
            color: "#ff5d01",
            is_code: true,
        },
        // Web markup & styling
        "html" | "htm" | "xhtml" => LanguageMeta {
            name: "HTML",
            category: "Code",
            color: "#e34c26",
            is_code: true,
        },
        "css" => LanguageMeta {
            name: "CSS",
            category: "Code",
            color: "#563d7c",
            is_code: true,
        },
        "scss" => LanguageMeta {
            name: "SCSS",
            category: "Code",
            color: "#c6538c",
            is_code: true,
        },
        "sass" => LanguageMeta {
            name: "SASS",
            category: "Code",
            color: "#a53b70",
            is_code: true,
        },
        "less" => LanguageMeta {
            name: "Less",
            category: "Code",
            color: "#1d365d",
            is_code: true,
        },
        "styl" => LanguageMeta {
            name: "Stylus",
            category: "Code",
            color: "#ff6347",
            is_code: true,
        },
        // Python
        "py" | "pyw" | "pyi" | "pyx" => LanguageMeta {
            name: "Python",
            category: "Code",
            color: "#3572A5",
            is_code: true,
        },
        // Java
        "java" | "jav" => LanguageMeta {
            name: "Java",
            category: "Code",
            color: "#b07219",
            is_code: true,
        },
        // Kotlin
        "kt" | "kts" => LanguageMeta {
            name: "Kotlin",
            category: "Code",
            color: "#A97BFF",
            is_code: true,
        },
        // Scala
        "scala" | "sc" => LanguageMeta {
            name: "Scala",
            category: "Code",
            color: "#c22d40",
            is_code: true,
        },
        // Groovy
        "groovy" | "gvy" | "gradle" => LanguageMeta {
            name: "Groovy",
            category: "Code",
            color: "#4298b8",
            is_code: true,
        },
        // C#
        "cs" | "csx" => LanguageMeta {
            name: "C#",
            category: "Code",
            color: "#178600",
            is_code: true,
        },
        // F#
        "fs" | "fsi" | "fsx" => LanguageMeta {
            name: "F#",
            category: "Code",
            color: "#b845fc",
            is_code: true,
        },
        // Visual Basic
        "vb" | "vbs" => LanguageMeta {
            name: "Visual Basic",
            category: "Code",
            color: "#945db7",
            is_code: true,
        },
        // Swift
        "swift" => LanguageMeta {
            name: "Swift",
            category: "Code",
            color: "#F05138",
            is_code: true,
        },
        // Objective-C & Objective-C++
        "m" => LanguageMeta {
            name: "Objective-C",
            category: "Code",
            color: "#438eff",
            is_code: true,
        },
        "mm" => LanguageMeta {
            name: "Objective-C++",
            category: "Code",
            color: "#6866fb",
            is_code: true,
        },
        // Dart
        "dart" => LanguageMeta {
            name: "Dart",
            category: "Code",
            color: "#00B4AB",
            is_code: true,
        },
        // Ruby
        "rb" | "rbw" | "rake" | "gemspec" | "ru" => LanguageMeta {
            name: "Ruby",
            category: "Code",
            color: "#701516",
            is_code: true,
        },
        // Crystal
        "cr" => LanguageMeta {
            name: "Crystal",
            category: "Code",
            color: "#000100",
            is_code: true,
        },
        // PHP
        "php" | "phtml" | "php3" | "php4" | "php5" | "phps" => LanguageMeta {
            name: "PHP",
            category: "Code",
            color: "#4F5D95",
            is_code: true,
        },
        // Perl
        "pl" | "pm" | "t" => LanguageMeta {
            name: "Perl",
            category: "Code",
            color: "#0298c3",
            is_code: true,
        },
        // Lua
        "lua" => LanguageMeta {
            name: "Lua",
            category: "Code",
            color: "#000080",
            is_code: true,
        },
        "luau" => LanguageMeta {
            name: "Luau",
            category: "Code",
            color: "#00A2FF",
            is_code: true,
        },
        // R
        "r" | "rmd" => LanguageMeta {
            name: "R",
            category: "Code",
            color: "#198CE7",
            is_code: true,
        },
        // Julia
        "jl" => LanguageMeta {
            name: "Julia",
            category: "Code",
            color: "#a270ba",
            is_code: true,
        },
        // Shell
        "sh" | "bash" | "zsh" | "fish" | "ksh" | "csh" | "tcsh" => LanguageMeta {
            name: "Shell",
            category: "Code",
            color: "#89e051",
            is_code: true,
        },
        // PowerShell
        "ps1" | "psm1" | "psd1" => LanguageMeta {
            name: "PowerShell",
            category: "Code",
            color: "#012456",
            is_code: true,
        },
        // Batch
        "bat" | "cmd" => LanguageMeta {
            name: "Batch",
            category: "Code",
            color: "#C1F12E",
            is_code: true,
        },
        // AppleScript
        "applescript" | "scpt" => LanguageMeta {
            name: "AppleScript",
            category: "Code",
            color: "#101F1F",
            is_code: true,
        },
        // Elixir & Erlang
        "ex" | "exs" => LanguageMeta {
            name: "Elixir",
            category: "Code",
            color: "#6e4a7e",
            is_code: true,
        },
        "erl" | "hrl" => LanguageMeta {
            name: "Erlang",
            category: "Code",
            color: "#B83998",
            is_code: true,
        },
        // Clojure
        "clj" | "cljs" | "cljc" | "edn" => LanguageMeta {
            name: "Clojure",
            category: "Code",
            color: "#db5855",
            is_code: true,
        },
        // Haskell
        "hs" | "lhs" => LanguageMeta {
            name: "Haskell",
            category: "Code",
            color: "#5e5086",
            is_code: true,
        },
        // Elm & PureScript
        "elm" => LanguageMeta {
            name: "Elm",
            category: "Code",
            color: "#60B5CC",
            is_code: true,
        },
        "purs" => LanguageMeta {
            name: "PureScript",
            category: "Code",
            color: "#1D222D",
            is_code: true,
        },
        // OCaml & Reason
        "ml" | "mli" | "re" | "rei" => LanguageMeta {
            name: "OCaml",
            category: "Code",
            color: "#ef7a08",
            is_code: true,
        },
        // Scheme & Lisp
        "scm" | "ss" => LanguageMeta {
            name: "Scheme",
            category: "Code",
            color: "#1e4aec",
            is_code: true,
        },
        "rkt" => LanguageMeta {
            name: "Racket",
            category: "Code",
            color: "#3c5caa",
            is_code: true,
        },
        "lisp" | "lsp" | "cl" => LanguageMeta {
            name: "Common Lisp",
            category: "Code",
            color: "#3fb68b",
            is_code: true,
        },
        // Database & Query Languages
        "sql" | "mysql" | "pgsql" | "cql" | "pls" => LanguageMeta {
            name: "SQL",
            category: "Code",
            color: "#e38c00",
            is_code: true,
        },
        "graphql" | "gql" => LanguageMeta {
            name: "GraphQL",
            category: "Code",
            color: "#e10098",
            is_code: true,
        },
        "prisma" => LanguageMeta {
            name: "Prisma",
            category: "Code",
            color: "#0c344b",
            is_code: true,
        },
        "proto" => LanguageMeta {
            name: "Protocol Buffer",
            category: "Code",
            color: "#4f5d95",
            is_code: true,
        },
        "thrift" => LanguageMeta {
            name: "Thrift",
            category: "Code",
            color: "#6e7681",
            is_code: true,
        },
        // Smart Contracts
        "sol" => LanguageMeta {
            name: "Solidity",
            category: "Code",
            color: "#AA6746",
            is_code: true,
        },
        "move" => LanguageMeta {
            name: "Move",
            category: "Code",
            color: "#4a90e2",
            is_code: true,
        },
        // Hardware & Verilog
        "v" | "vh" => LanguageMeta {
            name: "Verilog",
            category: "Code",
            color: "#b2b7f8",
            is_code: true,
        },
        "sv" | "svh" => LanguageMeta {
            name: "SystemVerilog",
            category: "Code",
            color: "#DAE1C0",
            is_code: true,
        },
        "vhd" | "vhdl" => LanguageMeta {
            name: "VHDL",
            category: "Code",
            color: "#adb2cb",
            is_code: true,
        },
        // Shaders & Game Dev
        "glsl" | "vert" | "frag" | "geom" | "comp" => LanguageMeta {
            name: "GLSL",
            category: "Code",
            color: "#5686a5",
            is_code: true,
        },
        "hlsl" | "hlsli" | "fx" => LanguageMeta {
            name: "HLSL",
            category: "Code",
            color: "#aace60",
            is_code: true,
        },
        "wgsl" => LanguageMeta {
            name: "WGSL",
            category: "Code",
            color: "#0055ff",
            is_code: true,
        },
        "gd" | "gdshader" => LanguageMeta {
            name: "GDScript",
            category: "Code",
            color: "#355570",
            is_code: true,
        },
        // WebAssembly Text
        "wat" | "wast" => LanguageMeta {
            name: "WebAssembly Text",
            category: "Code",
            color: "#04133b",
            is_code: true,
        },

        // --- MODERN & EMERGING LANGUAGES ---
        "mojo" => LanguageMeta {
            name: "Mojo",
            category: "Code",
            color: "#ff4b00",
            is_code: true,
        },
        "gleam" => LanguageMeta {
            name: "Gleam",
            category: "Code",
            color: "#ffaff3",
            is_code: true,
        },
        "ha" => LanguageMeta {
            name: "Hare",
            category: "Code",
            color: "#880e4f",
            is_code: true,
        },
        "roc" => LanguageMeta {
            name: "Roc",
            category: "Code",
            color: "#7c3aed",
            is_code: true,
        },
        "koka" => LanguageMeta {
            name: "Koka",
            category: "Code",
            color: "#2563eb",
            is_code: true,
        },
        "gr" => LanguageMeta {
            name: "Grain",
            category: "Code",
            color: "#eab308",
            is_code: true,
        },
        "u" => LanguageMeta {
            name: "Unison",
            category: "Code",
            color: "#2dd4bf",
            is_code: true,
        },
        "tl" => LanguageMeta {
            name: "Teal",
            category: "Code",
            color: "#0284c7",
            is_code: true,
        },
        "janet" => LanguageMeta {
            name: "Janet",
            category: "Code",
            color: "#9333ea",
            is_code: true,
        },
        "fnl" => LanguageMeta {
            name: "Fennel",
            category: "Code",
            color: "#fff3d7",
            is_code: true,
        },
        "hy" => LanguageMeta {
            name: "Hy",
            category: "Code",
            color: "#7790b2",
            is_code: true,
        },
        "carp" => LanguageMeta {
            name: "Carp",
            category: "Code",
            color: "#9a3412",
            is_code: true,
        },

        // --- TEMPLATES & WEB ENGINES ---
        "njk" | "nunjucks" => LanguageMeta {
            name: "Nunjucks",
            category: "Code",
            color: "#3d5c5c",
            is_code: true,
        },
        "j2" | "jinja" | "jinja2" => LanguageMeta {
            name: "Jinja",
            category: "Code",
            color: "#b41717",
            is_code: true,
        },
        "hbs" | "handlebars" => LanguageMeta {
            name: "Handlebars",
            category: "Code",
            color: "#f7931e",
            is_code: true,
        },
        "mustache" => LanguageMeta {
            name: "Mustache",
            category: "Code",
            color: "#724b14",
            is_code: true,
        },
        "ejs" => LanguageMeta {
            name: "EJS",
            category: "Code",
            color: "#a91e50",
            is_code: true,
        },
        "pug" | "jade" => LanguageMeta {
            name: "Pug",
            category: "Code",
            color: "#a86454",
            is_code: true,
        },
        "haml" => LanguageMeta {
            name: "Haml",
            category: "Code",
            color: "#ece2a9",
            is_code: true,
        },
        "slim" => LanguageMeta {
            name: "Slim",
            category: "Code",
            color: "#2b2b2b",
            is_code: true,
        },
        "twig" => LanguageMeta {
            name: "Twig",
            category: "Code",
            color: "#c1d026",
            is_code: true,
        },
        "liquid" => LanguageMeta {
            name: "Liquid",
            category: "Code",
            color: "#67b8de",
            is_code: true,
        },
        "marko" => LanguageMeta {
            name: "Marko",
            category: "Code",
            color: "#ff6600",
            is_code: true,
        },

        // --- INFRASTRUCTURE & DEVOPS AS CODE ---
        "tf" | "tfvars" | "hcl" => LanguageMeta {
            name: "HCL / Terraform",
            category: "Code",
            color: "#844FBA",
            is_code: true,
        },
        "bicep" => LanguageMeta {
            name: "Bicep",
            category: "Code",
            color: "#519aba",
            is_code: true,
        },
        "nix" => LanguageMeta {
            name: "Nix",
            category: "Code",
            color: "#7e7eff",
            is_code: true,
        },
        "jsonnet" | "libjsonnet" => LanguageMeta {
            name: "Jsonnet",
            category: "Code",
            color: "#0064b0",
            is_code: true,
        },
        "dhall" => LanguageMeta {
            name: "Dhall",
            category: "Code",
            color: "#b5bbbf",
            is_code: true,
        },
        "cue" => LanguageMeta {
            name: "CUE",
            category: "Code",
            color: "#588b99",
            is_code: true,
        },
        "rego" => LanguageMeta {
            name: "Rego",
            category: "Code",
            color: "#7D9AB2",
            is_code: true,
        },
        "pp" => LanguageMeta {
            name: "Puppet",
            category: "Code",
            color: "#302B6D",
            is_code: true,
        },

        // --- SCIENTIFIC & PROOF ASSISTANTS ---
        "octave" => LanguageMeta {
            name: "GNU Octave",
            category: "Code",
            color: "#e16737",
            is_code: true,
        },
        "sci" | "sce" => LanguageMeta {
            name: "Scilab",
            category: "Code",
            color: "#ca0f21",
            is_code: true,
        },
        "do" | "ado" => LanguageMeta {
            name: "Stata",
            category: "Code",
            color: "#1a476f",
            is_code: true,
        },
        "sas" => LanguageMeta {
            name: "SAS",
            category: "Code",
            color: "#B34936",
            is_code: true,
        },
        "nb" | "wl" | "wls" => LanguageMeta {
            name: "Wolfram",
            category: "Code",
            color: "#dd1100",
            is_code: true,
        },
        "coq" => LanguageMeta {
            name: "Coq",
            category: "Code",
            color: "#d0b68c",
            is_code: true,
        },
        "agda" => LanguageMeta {
            name: "Agda",
            category: "Code",
            color: "#315665",
            is_code: true,
        },
        "lean" => LanguageMeta {
            name: "Lean",
            category: "Code",
            color: "#4a5568",
            is_code: true,
        },
        "idr" | "lidr" => LanguageMeta {
            name: "Idris",
            category: "Code",
            color: "#b30000",
            is_code: true,
        },

        // --- CLASSIC & ENTERPRISE ---
        "cbl" | "cob" | "cpy" => LanguageMeta {
            name: "COBOL",
            category: "Code",
            color: "#005ca5",
            is_code: true,
        },
        "rpg" | "rpgle" => LanguageMeta {
            name: "RPG",
            category: "Code",
            color: "#2b2b2b",
            is_code: true,
        },
        "pli" | "pl1" => LanguageMeta {
            name: "PL/I",
            category: "Code",
            color: "#3b82f6",
            is_code: true,
        },
        "abap" => LanguageMeta {
            name: "ABAP",
            category: "Code",
            color: "#E8274B",
            is_code: true,
        },
        "prg" => LanguageMeta {
            name: "FoxPro",
            category: "Code",
            color: "#c22d40",
            is_code: true,
        },
        "st" => LanguageMeta {
            name: "Smalltalk",
            category: "Code",
            color: "#596706",
            is_code: true,
        },
        "as" => LanguageMeta {
            name: "ActionScript",
            category: "Code",
            color: "#882B0F",
            is_code: true,
        },
        "cfm" | "cfc" => LanguageMeta {
            name: "ColdFusion",
            category: "Code",
            color: "#ed2cd0",
            is_code: true,
        },
        "awk" => LanguageMeta {
            name: "AWK",
            category: "Code",
            color: "#cc3300",
            is_code: true,
        },
        "sed" => LanguageMeta {
            name: "Sed",
            category: "Code",
            color: "#64b5f6",
            is_code: true,
        },
        "forth" | "fth" | "4th" => LanguageMeta {
            name: "Forth",
            category: "Code",
            color: "#341708",
            is_code: true,
        },
        "factor" => LanguageMeta {
            name: "Factor",
            category: "Code",
            color: "#636746",
            is_code: true,
        },
        "pike" => LanguageMeta {
            name: "Pike",
            category: "Code",
            color: "#005390",
            is_code: true,
        },

        // --- QUERY & GRAPH ---
        "cyp" | "cypher" => LanguageMeta {
            name: "Cypher",
            category: "Code",
            color: "#34c759",
            is_code: true,
        },
        "rq" | "sparql" => LanguageMeta {
            name: "SPARQL",
            category: "Code",
            color: "#0c479d",
            is_code: true,
        },
        "kql" => LanguageMeta {
            name: "Kusto KQL",
            category: "Code",
            color: "#0078d4",
            is_code: true,
        },
        "jq" => LanguageMeta {
            name: "jq",
            category: "Code",
            color: "#c7254e",
            is_code: true,
        },
        "xqy" | "xquery" => LanguageMeta {
            name: "XQuery",
            category: "Code",
            color: "#5232e7",
            is_code: true,
        },
        "xpath" => LanguageMeta {
            name: "XPath",
            category: "Code",
            color: "#1255f0",
            is_code: true,
        },

        // --- HARDWARE & EDA ---
        "kicad_pcb" | "kicad_sch" => LanguageMeta {
            name: "KiCad",
            category: "Code",
            color: "#2f80ed",
            is_code: true,
        },
        "brd" | "sch" => LanguageMeta {
            name: "EAGLE",
            category: "Code",
            color: "#cf222e",
            is_code: true,
        },
        "sp" | "cir" => LanguageMeta {
            name: "SPICE",
            category: "Code",
            color: "#800000",
            is_code: true,
        },
        "scad" => LanguageMeta {
            name: "OpenSCAD",
            category: "Code",
            color: "#f58220",
            is_code: true,
        },

        // --- GAMES & GRAMMARS ---
        "uc" => LanguageMeta {
            name: "UnrealScript",
            category: "Code",
            color: "#a54f4f",
            is_code: true,
        },
        "rpy" => LanguageMeta {
            name: "Ren'Py",
            category: "Code",
            color: "#ff7f7f",
            is_code: true,
        },
        "gml" => LanguageMeta {
            name: "GameMaker",
            category: "Code",
            color: "#71b417",
            is_code: true,
        },
        "ink" => LanguageMeta {
            name: "Ink",
            category: "Code",
            color: "#b4009e",
            is_code: true,
        },
        "g4" | "g" => LanguageMeta {
            name: "ANTLR",
            category: "Code",
            color: "#9B4F96",
            is_code: true,
        },
        "y" | "yacc" => LanguageMeta {
            name: "Bison / Yacc",
            category: "Code",
            color: "#4B6A9B",
            is_code: true,
        },
        "l" | "lex" => LanguageMeta {
            name: "Flex / Lex",
            category: "Code",
            color: "#DB8E32",
            is_code: true,
        },
        "ino" | "pde" => LanguageMeta {
            name: "Arduino",
            category: "Code",
            color: "#bd79d1",
            is_code: true,
        },
        "qml" => LanguageMeta {
            name: "QML",
            category: "Code",
            color: "#44a51c",
            is_code: true,
        },

        // --- NON-CODE FILES (Config, Documentation, Assets, Binaries, etc.) ---
        // Config & Data Formats
        "json" | "json5" | "jsonc" | "geojson" => LanguageMeta {
            name: "JSON",
            category: "Config",
            color: "#292929",
            is_code: false,
        },
        "yaml" | "yml" => LanguageMeta {
            name: "YAML",
            category: "Config",
            color: "#cb171e",
            is_code: false,
        },
        "toml" => LanguageMeta {
            name: "TOML",
            category: "Config",
            color: "#9c4221",
            is_code: false,
        },
        "xml" | "xsd" | "xsl" | "plist" => LanguageMeta {
            name: "XML",
            category: "Config",
            color: "#0060ac",
            is_code: false,
        },
        "ini" | "cfg" | "conf" | "properties" | "env" => LanguageMeta {
            name: "Config",
            category: "Config",
            color: "#d1d5db",
            is_code: false,
        },
        "csv" | "tsv" => LanguageMeta {
            name: "Spreadsheet Data",
            category: "Config",
            color: "#237346",
            is_code: false,
        },
        "lock" | "lockb" => LanguageMeta {
            name: "Lockfile",
            category: "Other",
            color: "#6e7681",
            is_code: false,
        },
        "pem" | "crt" | "key" | "cer" | "pfx" | "p12" | "pub" => LanguageMeta {
            name: "Certificate / Key",
            category: "Config",
            color: "#eab308",
            is_code: false,
        },
        "db" | "sqlite" | "sqlite3" | "mdb" | "accdb" => LanguageMeta {
            name: "Database File",
            category: "Assets",
            color: "#0284c7",
            is_code: false,
        },
        "ipynb" => LanguageMeta {
            name: "Jupyter Notebook",
            category: "Docs",
            color: "#DA5B0B",
            is_code: false,
        },

        // Documentation
        "md" | "markdown" | "mdown" | "mdx" => LanguageMeta {
            name: "Markdown",
            category: "Docs",
            color: "#083fa1",
            is_code: false,
        },
        "adoc" | "asciidoc" => LanguageMeta {
            name: "AsciiDoc",
            category: "Docs",
            color: "#73a0c5",
            is_code: false,
        },
        "rst" => LanguageMeta {
            name: "reStructuredText",
            category: "Docs",
            color: "#141414",
            is_code: false,
        },
        "tex" | "sty" | "cls" | "bib" => LanguageMeta {
            name: "TeX",
            category: "Docs",
            color: "#3D6117",
            is_code: false,
        },
        "txt" | "text" | "log" | "rtf" => LanguageMeta {
            name: "Text / Log",
            category: "Docs",
            color: "#6a737d",
            is_code: false,
        },
        "pdf" => LanguageMeta {
            name: "PDF Document",
            category: "Docs",
            color: "#b30b00",
            is_code: false,
        },

        // Images & Visual Assets
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "tiff" | "tif" | "ico" | "icns"
        | "avif" | "heic" | "svg" => LanguageMeta {
            name: "Image",
            category: "Assets",
            color: "#a371f7",
            is_code: false,
        },
        // Videos
        "mp4" | "mov" | "avi" | "mkv" | "webm" | "flv" | "wmv" | "m4v" => LanguageMeta {
            name: "Video",
            category: "Assets",
            color: "#e5534b",
            is_code: false,
        },
        // Audio
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "opus" | "mid" => LanguageMeta {
            name: "Audio",
            category: "Assets",
            color: "#d29922",
            is_code: false,
        },
        // Fonts
        "ttf" | "otf" | "woff" | "woff2" | "eot" => LanguageMeta {
            name: "Font",
            category: "Assets",
            color: "#e9967a",
            is_code: false,
        },
        // 3D Models
        "obj" | "fbx" | "gltf" | "glb" | "blend" | "stl" | "dae" => LanguageMeta {
            name: "3D Model",
            category: "Assets",
            color: "#48d1cc",
            is_code: false,
        },

        // Archives
        "zip" | "tar" | "gz" | "tgz" | "bz2" | "tbz2" | "xz" | "txz" | "7z" | "rar" | "zst"
        | "lz4" | "iso" | "dmg" => LanguageMeta {
            name: "Archive",
            category: "Archives",
            color: "#57ab5a",
            is_code: false,
        },

        // Binaries & Bytecode
        "exe" | "dll" | "so" | "dylib" | "bin" | "hex" | "elf" | "wasm" | "o" | "a" | "lib"
        | "class" | "pyc" | "pyo" | "jar" | "war" => LanguageMeta {
            name: "Binary",
            category: "Binaries",
            color: "#768390",
            is_code: false,
        },

        // Unrecognized / Other
        _ => LanguageMeta {
            name: "Other",
            category: "Other",
            color: "#6e7681",
            is_code: false,
        },
    }
}

/// Algorithm to count lines of code excluding blank spaces.
/// Fast buffer reader, checks for binary characters first.
fn count_file_loc(path: &Path) -> u64 {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return 0,
    };

    let mut reader = BufReader::new(file);

    // Fast check first 512 bytes for null byte (binary file check)
    let mut header = [0u8; 512];
    let bytes_read = match reader.read(&mut header) {
        Ok(n) => n,
        Err(_) => return 0,
    };

    if header[..bytes_read].contains(&0) {
        return 0; // Binary file
    }

    // Reopen or rewind to count lines
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return 0,
    };
    let reader = BufReader::new(file);

    let mut loc: u64 = 0;
    for line in reader.lines().map_while(Result::ok) {
        // Count line only if it contains non-whitespace characters
        if !line.trim().is_empty() {
            loc += 1;
        }
    }
    loc
}

struct FlatItem {
    rel_path: String,
    is_dir: bool,
    is_code: bool,
    size: u64,
    loc: u64,
    language: Option<String>,
    category: String,
    color: String,
    commit_count: u32,
    last_modified_ts: Option<u64>,
}

struct GitFileMeta {
    commit_count: u32,
    last_modified_ts: Option<u64>,
}

fn fetch_git_metadata(repo_path: &Path) -> HashMap<String, GitFileMeta> {
    let mut map: HashMap<String, GitFileMeta> = HashMap::new();
    let git_dir = repo_path.join(".git");
    if !git_dir.exists() {
        return map;
    }

    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(repo_path)
        .args(["log", "-n", "1000", "--format=COMMIT:%ct", "--name-only"])
        .output();

    if let Ok(out) = output {
        if out.status.success() {
            if let Ok(text) = String::from_utf8(out.stdout) {
                let mut current_ts: Option<u64> = None;
                for line in text.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Some(ts_str) = trimmed.strip_prefix("COMMIT:") {
                        current_ts = ts_str.parse::<u64>().ok();
                    } else {
                        let entry = map.entry(trimmed.to_string()).or_insert(GitFileMeta {
                            commit_count: 0,
                            last_modified_ts: None,
                        });
                        entry.commit_count += 1;
                        if entry.last_modified_ts.is_none() {
                            entry.last_modified_ts = current_ts;
                        }
                    }
                }
            }
        }
    }
    map
}

pub fn scan_git_repository(
    repo_path_str: &str,
    respect_gitignore: bool,
) -> Result<ScanResult, String> {
    let start_time = Instant::now();
    let root_path = PathBuf::from(repo_path_str);
    if !root_path.exists() {
        return Err(format!("Directory does not exist: {}", repo_path_str));
    }

    // Safety guard: prevent scanning root filesystem or user home root directly
    if let Ok(canonical) = root_path.canonicalize() {
        if canonical == Path::new("/") {
            return Err(
                "Cannot scan the root filesystem '/'. Please select a specific repository folder."
                    .to_string(),
            );
        }
        if let Ok(home) = std::env::var("HOME") {
            if canonical == Path::new(&home) {
                return Err("Cannot scan entire user home directory directly. Please select a specific repository folder inside.".to_string());
            }
        }
    }

    let repo_name = root_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("repository")
        .to_string();

    // Collect Git history churn & timestamps in single fast command
    let git_meta = fetch_git_metadata(&root_path);

    let mut builder = WalkBuilder::new(&root_path);
    builder
        .hidden(true) // ignore hidden by default (.git, etc.)
        .git_ignore(respect_gitignore)
        .git_global(respect_gitignore)
        .git_exclude(respect_gitignore)
        .parents(true);

    let mut items: Vec<FlatItem> = Vec::new();

    for result in builder.build() {
        let entry = match result {
            Ok(e) => e,
            Err(_) => continue,
        };

        let path = entry.path();
        if path == root_path {
            continue;
        }

        // Skip internal .git folder explicitly if walkbuilder included it
        if path.components().any(|c| c.as_os_str() == ".git") {
            continue;
        }

        let rel_path = match path.strip_prefix(&root_path) {
            Ok(p) => p.to_string_lossy().to_string(),
            Err(_) => continue,
        };

        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        let is_dir = metadata.is_dir();
        let filename = path.file_name().and_then(|f| f.to_str()).unwrap_or("");

        // Retrieve git churn & timestamp or fallback to filesystem mtime
        let (file_commits, file_ts) = if let Some(gm) = git_meta.get(&rel_path) {
            (gm.commit_count, gm.last_modified_ts)
        } else {
            let fs_ts = metadata.modified().ok().and_then(|t| {
                t.duration_since(std::time::UNIX_EPOCH)
                    .ok()
                    .map(|d| d.as_secs())
            });
            (0, fs_ts)
        };

        if is_dir {
            items.push(FlatItem {
                rel_path,
                is_dir: true,
                is_code: false,
                size: 0,
                loc: 0,
                language: None,
                category: "Folder".to_string(),
                color: "#444c56".to_string(),
                commit_count: 0,
                last_modified_ts: None,
            });
        } else {
            let size = metadata.len();
            let meta = get_language_meta(filename);

            // Limit LOC counting to files under 20MB for performance and sanity
            let loc = if meta.is_code && size < 20 * 1024 * 1024 {
                count_file_loc(path)
            } else {
                0
            };

            items.push(FlatItem {
                rel_path,
                is_dir: false,
                is_code: meta.is_code,
                size,
                loc,
                language: Some(meta.name.to_string()),
                category: meta.category.to_string(),
                color: meta.color.to_string(),
                commit_count: file_commits,
                last_modified_ts: file_ts,
            });
        }
    }

    // Build the hierarchical tree from flat paths
    let root_node = FileNode {
        name: repo_name.clone(),
        path: "".to_string(),
        is_dir: true,
        is_code: false,
        loc: 0,
        size: 0,
        language: None,
        category: "Folder".to_string(),
        color: "#444c56".to_string(),
        children: Vec::new(),
        files_count: 0,
        dirs_count: 0,
        commit_count: 0,
        last_modified_ts: None,
    };

    // Fast tree assembly using a path lookup map
    let mut tree_map: HashMap<String, FileNode> = HashMap::new();
    tree_map.insert("".to_string(), root_node.clone());

    for item in items.iter() {
        let node = FileNode {
            name: Path::new(&item.rel_path)
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or(&item.rel_path)
                .to_string(),
            path: item.rel_path.clone(),
            is_dir: item.is_dir,
            is_code: item.is_code,
            loc: item.loc,
            size: item.size,
            language: item.language.clone(),
            category: item.category.clone(),
            color: item.color.clone(),
            children: Vec::new(),
            files_count: if item.is_dir { 0 } else { 1 },
            dirs_count: if item.is_dir { 1 } else { 0 },
            commit_count: item.commit_count,
            last_modified_ts: item.last_modified_ts,
        };
        tree_map.insert(item.rel_path.clone(), node);
    }

    // Aggregate recursively
    fn assemble_node(
        rel_path: &str,
        tree_map: &mut HashMap<String, FileNode>,
        all_paths: &[String],
    ) -> FileNode {
        let mut current = tree_map.remove(rel_path).unwrap_or_else(|| FileNode {
            name: "unknown".to_string(),
            path: rel_path.to_string(),
            is_dir: true,
            is_code: false,
            loc: 0,
            size: 0,
            language: None,
            category: "Folder".to_string(),
            color: "#444c56".to_string(),
            children: Vec::new(),
            files_count: 0,
            dirs_count: 0,
            commit_count: 0,
            last_modified_ts: None,
        });

        if !current.is_dir {
            return current;
        }

        // Find direct children
        let prefix = if rel_path.is_empty() {
            "".to_string()
        } else {
            format!("{}/", rel_path)
        };

        let mut child_paths = Vec::new();
        for p in all_paths {
            if p.starts_with(&prefix) && p != rel_path {
                let remainder = &p[prefix.len()..];
                if !remainder.contains('/') {
                    child_paths.push(p.clone());
                }
            }
        }

        let mut aggregated_loc = 0u64;
        let mut aggregated_size = 0u64;
        let mut aggregated_files = 0u64;
        let mut aggregated_dirs = 0u64;
        let mut aggregated_commits = 0u32;
        let mut max_modified_ts: Option<u64> = None;

        let mut built_children = Vec::new();
        for cp in child_paths {
            let child = assemble_node(&cp, tree_map, all_paths);
            aggregated_loc += child.loc;
            aggregated_size += child.size;
            aggregated_files += child.files_count;
            aggregated_commits += child.commit_count;
            if let Some(ts) = child.last_modified_ts {
                max_modified_ts = Some(max_modified_ts.map_or(ts, |m| m.max(ts)));
            }
            if child.is_dir {
                aggregated_dirs += 1 + child.dirs_count;
            }
            built_children.push(child);
        }

        // Sort children initially by LOC descending
        built_children.sort_by(|a, b| b.loc.cmp(&a.loc).then_with(|| b.size.cmp(&a.size)));

        current.loc = aggregated_loc;
        current.size = aggregated_size;
        current.files_count = aggregated_files;
        current.dirs_count = aggregated_dirs;
        current.commit_count = aggregated_commits;
        current.last_modified_ts = max_modified_ts;
        current.children = built_children;
        current
    }

    let all_paths: Vec<String> = items.iter().map(|i| i.rel_path.clone()).collect();
    let final_root = assemble_node("", &mut tree_map, &all_paths);

    // Compute language & category stats across all files
    let mut lang_map: HashMap<String, (u64, u64, u64, String)> = HashMap::new(); // (loc, size, files_count, color)
    let mut cat_map: HashMap<String, (u64, u64, u64, String)> = HashMap::new();

    for item in items.iter() {
        if !item.is_dir {
            if let Some(lang) = &item.language {
                let entry = lang_map
                    .entry(lang.clone())
                    .or_insert((0, 0, 0, item.color.clone()));
                entry.0 += item.loc;
                entry.1 += item.size;
                entry.2 += 1;
            }

            let cat_color = match item.category.as_str() {
                "Code" => "#58a6ff".to_string(),
                "Config" => "#d29922".to_string(),
                "Docs" => "#3fb950".to_string(),
                "Assets" => "#bc8cff".to_string(),
                "Archives" => "#f0883e".to_string(),
                "Binaries" => "#8b949e".to_string(),
                _ => "#6e7681".to_string(),
            };

            let centry = cat_map
                .entry(item.category.clone())
                .or_insert((0, 0, 0, cat_color));
            centry.0 += item.loc;
            centry.1 += item.size;
            centry.2 += 1;
        }
    }

    let total_loc = final_root.loc;
    let total_size = final_root.size;

    let mut languages: Vec<LanguageStat> = lang_map
        .into_iter()
        .map(|(name, (loc, size, count, color))| {
            let loc_percentage = if total_loc > 0 {
                (loc as f64 / total_loc as f64) * 100.0
            } else {
                0.0
            };
            let size_percentage = if total_size > 0 {
                (size as f64 / total_size as f64) * 100.0
            } else {
                0.0
            };
            LanguageStat {
                name,
                color,
                loc,
                size,
                files_count: count,
                loc_percentage,
                size_percentage,
            }
        })
        .collect();

    // Sort languages by LOC descending
    languages.sort_by(|a, b| b.loc.cmp(&a.loc).then_with(|| b.size.cmp(&a.size)));

    let mut categories: Vec<CategoryStat> = cat_map
        .into_iter()
        .map(|(name, (loc, size, count, color))| {
            let loc_percentage = if total_loc > 0 {
                (loc as f64 / total_loc as f64) * 100.0
            } else {
                0.0
            };
            let size_percentage = if total_size > 0 {
                (size as f64 / total_size as f64) * 100.0
            } else {
                0.0
            };
            CategoryStat {
                name,
                color,
                loc,
                size,
                files_count: count,
                loc_percentage,
                size_percentage,
            }
        })
        .collect();

    categories.sort_by_key(|a| std::cmp::Reverse(a.size));

    let scan_time_ms = start_time.elapsed().as_millis() as u64;

    Ok(ScanResult {
        repo_name,
        repo_path: repo_path_str.to_string(),
        root: final_root,
        total_loc,
        total_size,
        total_files: items.iter().filter(|i| !i.is_dir).count() as u64,
        total_dirs: items.iter().filter(|i| i.is_dir).count() as u64,
        languages,
        categories,
        scan_time_ms,
    })
}

/// Fallback / Demo sample generator matching the user's provided images (C, Assembly, Rust, Python, etc.)
pub fn get_sample_repository() -> ScanResult {
    let now = 1795300000u64; // baseline timestamp

    let mut root = FileNode {
        name: "RepoDirStat Sample".to_string(),
        path: "".to_string(),
        is_dir: true,
        is_code: false,
        loc: 184520,
        size: 73200000, // ~69.8 MB
        language: None,
        category: "Folder".to_string(),
        color: "#444c56".to_string(),
        children: Vec::new(),
        files_count: 248,
        dirs_count: 26,
        commit_count: 237,
        last_modified_ts: Some(now - 86400 * 2), // 2 days ago
    };

    // Subfolder: src (kernel / core)
    let src_node = FileNode {
        name: "src".to_string(),
        path: "src".to_string(),
        is_dir: true,
        is_code: false,
        loc: 172800,
        size: 48900000,
        language: None,
        category: "Folder".to_string(),
        color: "#444c56".to_string(),
        children: vec![
            FileNode {
                name: "main.c".to_string(),
                path: "src/main.c".to_string(),
                is_dir: false,
                is_code: true,
                loc: 94200,
                size: 26400000,
                language: Some("C".to_string()),
                category: "Code".to_string(),
                color: "#555555".to_string(),
                children: Vec::new(),
                files_count: 1,
                dirs_count: 0,
                commit_count: 84,
                last_modified_ts: Some(now - 86400 * 2), // 2 days ago (hotspot & fresh)
            },
            FileNode {
                name: "driver.c".to_string(),
                path: "src/driver.c".to_string(),
                is_dir: false,
                is_code: true,
                loc: 62400,
                size: 17800000,
                language: Some("C".to_string()),
                category: "Code".to_string(),
                color: "#555555".to_string(),
                children: Vec::new(),
                files_count: 1,
                dirs_count: 0,
                commit_count: 52,
                last_modified_ts: Some(now - 86400 * 18), // 18 days ago
            },
            FileNode {
                name: "boot.s".to_string(),
                path: "src/boot.s".to_string(),
                is_dir: false,
                is_code: true,
                loc: 9400,
                size: 2600000,
                language: Some("Assembly".to_string()),
                category: "Code".to_string(),
                color: "#6E4C13".to_string(),
                children: Vec::new(),
                files_count: 1,
                dirs_count: 0,
                commit_count: 6,
                last_modified_ts: Some(now - 86400 * 420), // 14 months ago (legacy)
            },
            FileNode {
                name: "memory.rs".to_string(),
                path: "src/memory.rs".to_string(),
                is_dir: false,
                is_code: true,
                loc: 6800,
                size: 2100000,
                language: Some("Rust".to_string()),
                category: "Code".to_string(),
                color: "#dea584".to_string(),
                children: Vec::new(),
                files_count: 1,
                dirs_count: 0,
                commit_count: 28,
                last_modified_ts: Some(now - 86400 * 8), // 8 days ago
            },
        ],
        files_count: 4,
        dirs_count: 0,
        commit_count: 170,
        last_modified_ts: Some(now - 86400 * 2),
    };

    // Subfolder: scripts
    let scripts_node = FileNode {
        name: "scripts".to_string(),
        path: "scripts".to_string(),
        is_dir: true,
        is_code: false,
        loc: 8200,
        size: 3400000,
        language: None,
        category: "Folder".to_string(),
        color: "#444c56".to_string(),
        children: vec![
            FileNode {
                name: "build.sh".to_string(),
                path: "scripts/build.sh".to_string(),
                is_dir: false,
                is_code: true,
                loc: 4800,
                size: 1900000,
                language: Some("Shell".to_string()),
                category: "Code".to_string(),
                color: "#89e051".to_string(),
                children: Vec::new(),
                files_count: 1,
                dirs_count: 0,
                commit_count: 14,
                last_modified_ts: Some(now - 86400 * 75), // 2.5 months ago
            },
            FileNode {
                name: "test_runner.py".to_string(),
                path: "scripts/test_runner.py".to_string(),
                is_dir: false,
                is_code: true,
                loc: 3400,
                size: 1500000,
                language: Some("Python".to_string()),
                category: "Code".to_string(),
                color: "#3572A5".to_string(),
                children: Vec::new(),
                files_count: 1,
                dirs_count: 0,
                commit_count: 42,
                last_modified_ts: Some(now - 86400 * 12), // 12 days ago
            },
        ],
        files_count: 2,
        dirs_count: 0,
        commit_count: 56,
        last_modified_ts: Some(now - 86400 * 12),
    };

    // Subfolder: assets / docs
    let docs_node = FileNode {
        name: "docs".to_string(),
        path: "docs".to_string(),
        is_dir: true,
        is_code: false,
        loc: 0,
        size: 20900000,
        language: None,
        category: "Folder".to_string(),
        color: "#444c56".to_string(),
        children: vec![
            FileNode {
                name: "architecture.md".to_string(),
                path: "docs/architecture.md".to_string(),
                is_dir: false,
                is_code: false,
                loc: 0,
                size: 180000,
                language: Some("Markdown".to_string()),
                category: "Docs".to_string(),
                color: "#083fa1".to_string(),
                children: Vec::new(),
                files_count: 1,
                dirs_count: 0,
                commit_count: 9,
                last_modified_ts: Some(now - 86400 * 140), // 4.5 months ago
            },
            FileNode {
                name: "diagram.png".to_string(),
                path: "docs/diagram.png".to_string(),
                is_dir: false,
                is_code: false,
                loc: 0,
                size: 20720000,
                language: Some("Image".to_string()),
                category: "Assets".to_string(),
                color: "#a371f7".to_string(),
                children: Vec::new(),
                files_count: 1,
                dirs_count: 0,
                commit_count: 2,
                last_modified_ts: Some(now - 86400 * 500), // > 1 year ago (legacy)
            },
        ],
        files_count: 2,
        dirs_count: 0,
        commit_count: 11,
        last_modified_ts: Some(now - 86400 * 140),
    };

    root.children = vec![src_node, scripts_node, docs_node];

    ScanResult {
        repo_name: "Linux-Lite Sample".to_string(),
        repo_path: "/sample/repo".to_string(),
        root,
        total_loc: 184520,
        total_size: 73200000,
        total_files: 8,
        total_dirs: 3,
        languages: vec![
            LanguageStat {
                name: "C".to_string(),
                color: "#555555".to_string(),
                loc: 156600,
                size: 44200000,
                files_count: 2,
                loc_percentage: 84.87,
                size_percentage: 60.38,
            },
            LanguageStat {
                name: "Assembly".to_string(),
                color: "#6E4C13".to_string(),
                loc: 9400,
                size: 2600000,
                files_count: 1,
                loc_percentage: 5.09,
                size_percentage: 3.55,
            },
            LanguageStat {
                name: "Rust".to_string(),
                color: "#dea584".to_string(),
                loc: 6800,
                size: 2100000,
                files_count: 1,
                loc_percentage: 3.69,
                size_percentage: 2.87,
            },
            LanguageStat {
                name: "Shell".to_string(),
                color: "#89e051".to_string(),
                loc: 4800,
                size: 1900000,
                files_count: 1,
                loc_percentage: 2.60,
                size_percentage: 2.60,
            },
            LanguageStat {
                name: "Markdown".to_string(),
                color: "#083fa1".to_string(),
                loc: 3520,
                size: 180000,
                files_count: 1,
                loc_percentage: 1.91,
                size_percentage: 0.25,
            },
            LanguageStat {
                name: "Python".to_string(),
                color: "#3572A5".to_string(),
                loc: 3400,
                size: 1500000,
                files_count: 1,
                loc_percentage: 1.84,
                size_percentage: 2.05,
            },
        ],
        categories: vec![
            CategoryStat {
                name: "Code".to_string(),
                color: "#58a6ff".to_string(),
                loc: 181000,
                size: 52300000,
                files_count: 6,
                loc_percentage: 98.09,
                size_percentage: 71.45,
            },
            CategoryStat {
                name: "Assets".to_string(),
                color: "#bc8cff".to_string(),
                loc: 0,
                size: 20720000,
                files_count: 1,
                loc_percentage: 0.0,
                size_percentage: 28.31,
            },
            CategoryStat {
                name: "Docs".to_string(),
                color: "#3fb950".to_string(),
                loc: 3520,
                size: 180000,
                files_count: 1,
                loc_percentage: 1.91,
                size_percentage: 0.25,
            },
        ],
        scan_time_ms: 12,
    }
}
