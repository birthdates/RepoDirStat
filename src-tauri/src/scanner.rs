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
        "makefile" | "gnumakefile" => return LanguageMeta {
            name: "Makefile",
            category: "Code",
            color: "#427819",
            is_code: true,
        },
        "dockerfile" | "containerfile" => return LanguageMeta {
            name: "Dockerfile",
            category: "Config",
            color: "#384d54",
            is_code: true,
        },
        "cmakelists.txt" => return LanguageMeta {
            name: "CMake",
            category: "Code",
            color: "#DA3434",
            is_code: true,
        },
        "cargo.lock" | "package-lock.json" | "yarn.lock" | "pnpm-lock.yaml" | "gemfile.lock" | "composer.lock" => return LanguageMeta {
            name: "Lockfile",
            category: "Other",
            color: "#6e7681",
            is_code: false,
        },
        ".gitignore" | ".gitattributes" | ".gitmodules" => return LanguageMeta {
            name: "Git",
            category: "Other",
            color: "#f05032",
            is_code: false,
        },
        _ => {}
    }

    let ext = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        // C & C++
        "c" | "h" => LanguageMeta {
            name: "C",
            category: "Code",
            color: "#555555",
            is_code: true,
        },
        "cpp" | "cxx" | "cc" | "hpp" | "hxx" | "hh" | "c++" | "h++" => LanguageMeta {
            name: "C++",
            category: "Code",
            color: "#f34b7d",
            is_code: true,
        },
        // Assembly
        "s" | "asm" => LanguageMeta {
            name: "Assembly",
            category: "Code",
            color: "#6E4C13",
            is_code: true,
        },
        // Rust
        "rs" => LanguageMeta {
            name: "Rust",
            category: "Code",
            color: "#dea584",
            is_code: true,
        },
        // TypeScript
        "ts" => LanguageMeta {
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
        // Python
        "py" | "pyw" | "pyi" => LanguageMeta {
            name: "Python",
            category: "Code",
            color: "#3572A5",
            is_code: true,
        },
        // Java
        "java" => LanguageMeta {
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
        // Go
        "go" => LanguageMeta {
            name: "Go",
            category: "Code",
            color: "#00ADD8",
            is_code: true,
        },
        // C#
        "cs" => LanguageMeta {
            name: "C#",
            category: "Code",
            color: "#178600",
            is_code: true,
        },
        // Swift
        "swift" => LanguageMeta {
            name: "Swift",
            category: "Code",
            color: "#F05138",
            is_code: true,
        },
        // Shell
        "sh" | "bash" | "zsh" | "fish" => LanguageMeta {
            name: "Shell",
            category: "Code",
            color: "#89e051",
            is_code: true,
        },
        // Ruby
        "rb" | "rake" | "gemspec" => LanguageMeta {
            name: "Ruby",
            category: "Code",
            color: "#701516",
            is_code: true,
        },
        // PHP
        "php" | "phtml" => LanguageMeta {
            name: "PHP",
            category: "Code",
            color: "#4F5D95",
            is_code: true,
        },
        // Web markup & styling
        "html" | "htm" => LanguageMeta {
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
        "scss" | "sass" => LanguageMeta {
            name: "SCSS",
            category: "Code",
            color: "#c6538c",
            is_code: true,
        },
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
        // Database
        "sql" => LanguageMeta {
            name: "SQL",
            category: "Code",
            color: "#e38c00",
            is_code: true,
        },
        // Config & Data (treated as non-code)
        "json" => LanguageMeta {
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
        "xml" | "svg" => LanguageMeta {
            name: "XML",
            category: "Config",
            color: "#0060ac",
            is_code: false,
        },
        "lock" => LanguageMeta {
            name: "Lockfile",
            category: "Other",
            color: "#6e7681",
            is_code: false,
        },
        // Documentation (treated as non-code)
        "md" | "markdown" => LanguageMeta {
            name: "Markdown",
            category: "Docs",
            color: "#083fa1",
            is_code: false,
        },
        "txt" | "rst" | "adoc" => LanguageMeta {
            name: "Documentation",
            category: "Docs",
            color: "#6a737d",
            is_code: false,
        },
        // Images & Assets
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "ico" | "icns" | "bmp" => LanguageMeta {
            name: "Image",
            category: "Assets",
            color: "#a371f7",
            is_code: false,
        },
        "mp4" | "mov" | "avi" | "webm" | "m4v" => LanguageMeta {
            name: "Video",
            category: "Assets",
            color: "#e5534b",
            is_code: false,
        },
        "mp3" | "wav" | "flac" | "ogg" | "aac" => LanguageMeta {
            name: "Audio",
            category: "Assets",
            color: "#d29922",
            is_code: false,
        },
        "zip" | "tar" | "gz" | "bz2" | "xz" | "7z" | "rar" => LanguageMeta {
            name: "Archive",
            category: "Archives",
            color: "#57ab5a",
            is_code: false,
        },
        "wasm" | "dylib" | "so" | "dll" | "bin" | "exe" => LanguageMeta {
            name: "Binary",
            category: "Binaries",
            color: "#768390",
            is_code: false,
        },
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
    for line_result in reader.lines() {
        if let Ok(line) = line_result {
            // Count line only if it contains non-whitespace characters
            if !line.trim().is_empty() {
                loc += 1;
            }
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
}

pub fn scan_git_repository(repo_path_str: &str, respect_gitignore: bool) -> Result<ScanResult, String> {
    let start_time = Instant::now();
    let root_path = PathBuf::from(repo_path_str);
    if !root_path.exists() {
        return Err(format!("Directory does not exist: {}", repo_path_str));
    }

    let repo_name = root_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("repository")
        .to_string();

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
        };
        tree_map.insert(item.rel_path.clone(), node);
    }

    // Aggregate recursively
    fn assemble_node(rel_path: &str, tree_map: &mut HashMap<String, FileNode>, all_paths: &[String]) -> FileNode {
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

        let mut built_children = Vec::new();
        for cp in child_paths {
            let child = assemble_node(&cp, tree_map, all_paths);
            aggregated_loc += child.loc;
            aggregated_size += child.size;
            aggregated_files += child.files_count;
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
                let entry = lang_map.entry(lang.clone()).or_insert((0, 0, 0, item.color.clone()));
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

            let centry = cat_map.entry(item.category.clone()).or_insert((0, 0, 0, cat_color));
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

    categories.sort_by(|a, b| b.size.cmp(&a.size));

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
            },
        ],
        files_count: 4,
        dirs_count: 0,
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
            },
        ],
        files_count: 2,
        dirs_count: 0,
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
            },
        ],
        files_count: 2,
        dirs_count: 0,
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
