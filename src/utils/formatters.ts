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
  C: '#555555',
  'C++': '#f34b7d',
  'C#': '#178600',
  Assembly: '#6E4C13',
  Rust: '#dea584',
  Shell: '#89e051',
  Python: '#3572A5',
  Makefile: '#427819',
  TypeScript: '#3178c6',
  'TypeScript JSX': '#2b7489',
  JavaScript: '#f1e05a',
  'JavaScript JSX': '#e39a2b',
  Java: '#b07219',
  Kotlin: '#A97BFF',
  Go: '#00ADD8',
  Swift: '#F05138',
  Ruby: '#701516',
  PHP: '#4F5D95',
  HTML: '#e34c26',
  CSS: '#563d7c',
  SCSS: '#c6538c',
  Vue: '#41b883',
  Svelte: '#ff3e00',
  SQL: '#e38c00',
  JSON: '#292929',
  YAML: '#cb171e',
  TOML: '#9c4221',
  Markdown: '#083fa1',
  Dockerfile: '#384d54',
  Image: '#a371f7',
  Other: '#6e7681',
};
