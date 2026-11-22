export type MetricMode = 'loc' | 'size';
export type ColorMode = 'language' | 'churn' | 'age';

export type SortField = 'loc' | 'size' | 'name';
export type SortOrder = 'asc' | 'desc';

export interface FileNode {
  name: string;
  path: string; // Relative path from repository root
  is_dir: boolean;
  is_code: boolean;
  loc: number;
  size: number;
  language?: string | null;
  category: string;
  color: string;
  children: FileNode[];
  files_count: number;
  dirs_count: number;
  commit_count?: number;
  last_modified_ts?: number | null;
}

export interface LanguageStat {
  name: string;
  color: string;
  loc: number;
  size: number;
  files_count: number;
  loc_percentage: number;
  size_percentage: number;
}

export interface CategoryStat {
  name: string;
  color: string;
  loc: number;
  size: number;
  files_count: number;
  loc_percentage: number;
  size_percentage: number;
}

export interface ScanResult {
  repo_name: string;
  repo_path: string;
  root: FileNode;
  total_loc: number;
  total_size: number;
  total_files: number;
  total_dirs: number;
  languages: LanguageStat[];
  categories: CategoryStat[];
  scan_time_ms: number;
}

export interface TreemapRect {
  node: FileNode;
  x0: number;
  y0: number;
  x1: number;
  y1: number;
  width: number;
  height: number;
}
