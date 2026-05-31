/** Tauri invoke() 返回类型声明 */

// 游戏管理
export interface DownloadedItem {
  name: string;
  path: string;
}

export interface InstalledFile {
  file_name: string;
  file_path: string;
  file_size: number;
  disabled: boolean;
}

export interface InstalledMod {
  mod_name: string;
  mod_version: string;
  file_name: string;
  file_path: string;
  file_size: number;
  disabled: boolean;
}

export interface GameVersion {
  id: string;
  type: string;
  url: string;
  time: string;
  releaseTime: string;
}

export interface LaunchResult {
  success: boolean;
  message: string;
}

// 模组搜索
export interface ModSearchResult {
  id: string;
  name: string;
  author: string;
  summary: string;
  logo_url: string | null;
  downloads_count: number;
  categories_list: string[];
  latest_version: string;
}

export interface ModSearchResponse {
  results: ModSearchResult[];
  total_count: number;
}

export interface ProjectVersion {
  id: string;
  version_number: string;
  date_published: string;
  game_versions: string[];
  loaders: string[];
  files: VersionFile[];
}

export interface VersionFile {
  file_name: string;
  file_size: number;
  download_url: string;
}

export interface DependencyInfo {
  project_id: string;
  title: string;
  description: string;
  icon_url: string | null;
  slug: string;
  dependency_type: "required" | "recommended" | "optional";
}

// 推荐系统
export interface RecommendationItem {
  project_id: string;
  title: string;
  description: string;
  icon_url: string;
  slug: string;
  reason: string;
  is_required: boolean;
}

// 设置/系统
export interface SystemInfo {
  os: string;
  arch: string;
  memory_total_mb: number;
  cpu_cores: number;
  screen_width: number;
  screen_height: number;
  gpu_name: string;
}

export interface DetectedJdk {
  path: string;
  version: string;
  source: string;
}

export interface AppConfig {
  alpha_agreed?: boolean;
  java_path?: string;
  memory_mb?: number;
  jvm_args?: string;
  launch_preset?: string;
  accent_theme?: string;
  sidebar_collapsed?: boolean;
}

// 下载
export interface DownloadProgress {
  id: string;
  downloaded_bytes: number;
  total_bytes: number;
  speed: number;
}

// 日志
export interface LogEntry {
  timestamp: string;
  level: string;
  module: string;
  message: string;
}

// Toast
export interface ToastItem {
  id: number;
  type: "success" | "error" | "info";
  message: string;
}
