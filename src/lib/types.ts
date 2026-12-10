export type ItemKind = "file" | "envvar";
export type Category = "ai" | "env" | "dev" | "custom";

export const CATEGORY_LABEL: Record<Category, string> = {
  ai: "AI 工具配置",
  env: "系统环境变量",
  dev: "开发工具配置",
  custom: "自定义目录",
};

export interface CatalogItem {
  id: string;
  category: Category;
  label: string;
  description: string;
  kind: ItemKind;
  source: string;
  resolved: string;
  sensitive: boolean;
  defaultSelected: boolean;
  exists: boolean;
}

export interface EnvVar {
  scope: string;
  name: string;
  value: string;
  sensitive: boolean;
}

export interface ManifestItem {
  id: string;
  category: Category;
  kind: ItemKind;
  source: string;
  target: string;
  sha256: string | null;
  sensitive: boolean;
  archivePath: string | null;
  env: EnvVar | null;
}

export interface Manifest {
  schemaVersion: number;
  createdAt: string;
  sourceHost: string;
  encrypted: boolean;
  items: ManifestItem[];
}

export interface BundleInfo {
  path: string;
  size: number;
  sha256: string;
  itemCount: number;
  encrypted: boolean;
}

export interface SensitiveHit {
  itemId: string;
  pattern: string;
  sample: string;
}

export interface PreviewItem {
  id: string;
  category: Category;
  kind: ItemKind;
  target: string;
  sensitive: boolean;
  exists: boolean;
  action: "add" | "overwrite" | "env";
  env: EnvVar | null;
}

export interface InspectResult {
  manifest: Manifest;
  preview: PreviewItem[];
}

export interface RestoreFailure {
  item: string;
  reason: string;
}

export interface RestoreReport {
  restored: string[];
  skipped: string[];
  failed: RestoreFailure[];
  backupDir: string | null;
}

export interface CreateRequest {
  selectedIds: string[];
  customDirs: string[];
  passphrase: string;
  outputPath: string;
}

export interface RestoreRequest {
  path: string;
  passphrase: string;
  selectedIds: string[];
}
