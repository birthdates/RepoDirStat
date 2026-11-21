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

  // Smart Contracts & Hardware
  Solidity: '#AA6746',
  Move: '#4a90e2',
  Verilog: '#b2b7f8',
  SystemVerilog: '#DAE1C0',
  VHDL: '#adb2cb',

  // Shaders & Graphics
  GLSL: '#5686a5',
  HLSL: '#aace60',
  WGSL: '#0055ff',
  GDScript: '#355570',
  'WebAssembly Text': '#04133b',

  // Build & Config
  Makefile: '#427819',
  Dockerfile: '#384d54',
  CMake: '#DA3434',
  JSON: '#292929',
  YAML: '#cb171e',
  TOML: '#9c4221',
  XML: '#0060ac',
  Config: '#d1d5db',
  'Spreadsheet Data': '#237346',
  Lockfile: '#6e7681',
  Git: '#f05032',

  // Documentation
  Markdown: '#083fa1',
  AsciiDoc: '#73a0c5',
  reStructuredText: '#141414',
  TeX: '#3D6117',
  'Text / Log': '#6a737d',
  'PDF Document': '#b30b00',
  License: '#6a737d',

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
