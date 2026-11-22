export function formatNumber(num: number): string {
  return new Intl.NumberFormat('en-US').format(Math.round(num));
}

export function formatBytes(bytes: number, decimals = 1): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const dm = decimals < 0 ? 0 : decimals;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  if (i < 0) return `${bytes} B`;
  const safeI = Math.min(i, sizes.length - 1);
  return `${parseFloat((bytes / Math.pow(k, safeI)).toFixed(dm))} ${sizes[safeI]}`;
}

export function formatPercent(value: number, decimals = 1): string {
  return `${value.toFixed(decimals)}%`;
}

export function formatRelativeTime(timestamp?: number | null): string {
  if (!timestamp || timestamp <= 0) return 'Untracked';
  
  // Standardize timestamp in seconds vs milliseconds
  const tsMs = timestamp < 1e11 ? timestamp * 1000 : timestamp;
  const now = Date.now();
  const diffSec = Math.max(0, Math.floor((now - tsMs) / 1000));
  
  const day = 86400;
  if (diffSec < 3600) return 'Just now';
  if (diffSec < day) return `${Math.floor(diffSec / 3600)}h ago`;
  const days = Math.floor(diffSec / day);
  if (days === 1) return 'Yesterday';
  if (days < 30) return `${days}d ago`;
  const months = Math.floor(days / 30);
  if (months < 12) return `${months}mo ago`;
  const years = (days / 365).toFixed(1);
  return `${years}y ago`;
}

// Git Churn Color Scale: Navy -> Amber -> Orange -> Crimson Hotspot
export function getChurnColor(commits: number, maxCommits = 50): string {
  if (commits <= 0) return '#1b2a4a'; // Quiet
  const ratio = Math.min(1, commits / Math.max(5, maxCommits));
  if (ratio < 0.15) return '#23416d';
  if (ratio < 0.35) return '#3b5c92';
  if (ratio < 0.55) return '#d29922'; // Warm
  if (ratio < 0.8) return '#f0883e';  // High churn
  return '#da3633';                   // Crimson Hotspot
}

// Code Age Color Scale: Fresh Emerald (<30d) -> Blue (<6mo) -> Amber (<1y) -> Cool Gray (>1y)
export function getAgeColor(timestamp?: number | null): string {
  if (!timestamp || timestamp <= 0) return '#30363d';
  const tsMs = timestamp < 1e11 ? timestamp * 1000 : timestamp;
  const diffDays = Math.max(0, (Date.now() - tsMs) / (1000 * 86400));

  if (diffDays <= 30) return '#2ea043';  // Fresh (< 30 days)
  if (diffDays <= 90) return '#238636';  // Active (< 3 months)
  if (diffDays <= 180) return '#388bfd'; // Warm (< 6 months)
  if (diffDays <= 365) return '#d29922'; // Aging (< 1 year)
  return '#484f58';                      // Legacy (> 1 year)
}

// GitHub Official Language Colors for display
export const LANGUAGE_COLORS: Record<string, string> = {
  // Systems & Native
  C: '#555555',
  'C++': '#f34b7d',
  'C#': '#178600',
  Rust: '#dea584',
  Zig: '#ec915c',
  D: '#ba595e',
  Nim: '#ffc200',
  Go: '#00ADD8',
  Assembly: '#6E4C13',
  Fortran: '#4d41b1',
  Ada: '#02f88c',
  V: '#4f87c4',
  Odin: '#60a5fa',
  Pascal: '#E3F171',

  // Modern & Emerging
  Mojo: '#ff4b00',
  Gleam: '#ffaff3',
  Hare: '#880e4f',
  Roc: '#7c3aed',
  Koka: '#2563eb',
  Grain: '#eab308',
  Unison: '#2dd4bf',
  Teal: '#0284c7',
  Janet: '#9333ea',
  Fennel: '#fff3d7',
  Hy: '#7790b2',
  Carp: '#9a3412',

  // Web & UI
  TypeScript: '#3178c6',
  'TypeScript JSX': '#2b7489',
  JavaScript: '#f1e05a',
  'JavaScript JSX': '#e39a2b',
  HTML: '#e34c26',
  CSS: '#563d7c',
  SCSS: '#c6538c',
  SASS: '#a53b70',
  Less: '#1d365d',
  Stylus: '#ff6347',
  Vue: '#41b883',
  Svelte: '#ff3e00',
  Astro: '#ff5d01',

  // Web Templates
  Nunjucks: '#3d5c5c',
  Jinja: '#b41717',
  Handlebars: '#f7931e',
  Mustache: '#724b14',
  EJS: '#a91e50',
  Pug: '#a86454',
  Haml: '#ece2a9',
  Slim: '#2b2b2b',
  Twig: '#c1d026',
  Liquid: '#67b8de',
  Marko: '#ff6600',

  // DevOps & IaC
  'HCL / Terraform': '#844FBA',
  Bicep: '#519aba',
  Nix: '#7e7eff',
  Jsonnet: '#0064b0',
  Dhall: '#b5bbbf',
  CUE: '#588b99',
  Rego: '#7D9AB2',
  Puppet: '#302B6D',

  // JVM & Managed
  Java: '#b07219',
  Kotlin: '#A97BFF',
  Scala: '#c22d40',
  Groovy: '#4298b8',
  'F#': '#b845fc',
  'Visual Basic': '#945db7',
  Swift: '#F05138',
  'Objective-C': '#438eff',
  'Objective-C++': '#6866fb',
  Dart: '#00B4AB',

  // Scripting & Dynamic
  Python: '#3572A5',
  Ruby: '#701516',
  Crystal: '#000100',
  PHP: '#4F5D95',
  Perl: '#0298c3',
  Lua: '#000080',
  Luau: '#00A2FF',
  R: '#198CE7',
  Julia: '#a270ba',
  Shell: '#89e051',
  PowerShell: '#012456',
  Batch: '#C1F12E',
  AppleScript: '#101F1F',

  // Scientific & Math
  'GNU Octave': '#e16737',
  Scilab: '#ca0f21',
  Stata: '#1a476f',
  SAS: '#B34936',
  Wolfram: '#dd1100',
  Coq: '#d0b68c',
  Agda: '#315665',
  Lean: '#4a5568',
  Idris: '#b30000',

  // Classic & Enterprise
  COBOL: '#005ca5',
  RPG: '#2b2b2b',
  'PL/I': '#3b82f6',
  ABAP: '#E8274B',
  FoxPro: '#c22d40',
  Smalltalk: '#596706',
  ActionScript: '#882B0F',
  ColdFusion: '#ed2cd0',
  AWK: '#cc3300',
  Sed: '#64b5f6',
  Forth: '#341708',
  Factor: '#636746',
  Pike: '#005390',

  // Functional
  Elixir: '#6e4a7e',
  Erlang: '#B83998',
  Clojure: '#db5855',
  Haskell: '#5e5086',
  Elm: '#60B5CC',
  PureScript: '#1D222D',
  OCaml: '#ef7a08',
  Scheme: '#1e4aec',
  Racket: '#3c5caa',
  'Common Lisp': '#3fb68b',

  // Database & Query
  SQL: '#e38c00',
  GraphQL: '#e10098',
  Prisma: '#0c344b',
  'Protocol Buffer': '#4f5d95',
  Thrift: '#6e7681',
  Cypher: '#34c759',
  SPARQL: '#0c479d',
  'Kusto KQL': '#0078d4',
  jq: '#c7254e',
  XQuery: '#5232e7',
  XPath: '#1255f0',

  // Smart Contracts & Hardware
  Solidity: '#AA6746',
  Move: '#4a90e2',
  Verilog: '#b2b7f8',
  SystemVerilog: '#DAE1C0',
  VHDL: '#adb2cb',
  KiCad: '#2f80ed',
  EAGLE: '#cf222e',
  SPICE: '#800000',
  OpenSCAD: '#f58220',

  // Shaders & Graphics
  GLSL: '#5686a5',
  HLSL: '#aace60',
  WGSL: '#0055ff',
  GDScript: '#355570',
  'WebAssembly Text': '#04133b',
  UnrealScript: '#a54f4f',
  "Ren'Py": '#ff7f7f',
  GameMaker: '#71b417',
  Ink: '#b4009e',

  // Parsers & Arduino
  ANTLR: '#9B4F96',
  'Bison / Yacc': '#4B6A9B',
  'Flex / Lex': '#DB8E32',
  Arduino: '#bd79d1',
  QML: '#44a51c',

  // Build & Config
  Makefile: '#427819',
  Dockerfile: '#384d54',
  CMake: '#DA3434',
  Earthly: '#2ea44f',
  JSON: '#292929',
  YAML: '#cb171e',
  TOML: '#9c4221',
  XML: '#0060ac',
  Config: '#d1d5db',
  'Spreadsheet Data': '#237346',
  Lockfile: '#6e7681',
  Git: '#f05032',
  'Certificate / Key': '#eab308',
  'Database File': '#0284c7',

  // Documentation
  Markdown: '#083fa1',
  'Jupyter Notebook': '#DA5B0B',
  AsciiDoc: '#73a0c5',
  reStructuredText: '#141414',
  TeX: '#3D6117',
  'Text / Log': '#6a737d',
  'PDF Document': '#b30b00',
  License: '#6a737d',
  Documentation: '#6a737d',

  // Assets & Binaries
  Image: '#a371f7',
  Video: '#e5534b',
  Audio: '#d29922',
  Font: '#e9967a',
  '3D Model': '#48d1cc',
  Archive: '#57ab5a',
  Binary: '#768390',
  Other: '#6e7681',
};
