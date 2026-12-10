use serde::{Deserialize, Serialize};

/// 采集项类型：文件/目录 或 环境变量块
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    File,
    EnvVar,
}

/// 内置采集项目录项（返回给前端展示）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItem {
    pub id: String,
    pub category: String,
    pub label: String,
    pub description: String,
    pub kind: ItemKind,
    /// 路径模板（含 %USERPROFILE% 等占位符）
    pub source: String,
    /// 展开后的真实路径，便于前端展示
    pub resolved: String,
    pub sensitive: bool,
    pub default_selected: bool,
    pub exists: bool,
}

/// 单个环境变量
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvVar {
    pub scope: String,
    pub name: String,
    pub value: String,
    pub sensitive: bool,
}

/// 迁移包内的单个条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestItem {
    pub id: String,
    pub category: String,
    pub kind: ItemKind,
    /// 源（真实路径或环境变量名）
    pub source: String,
    /// 还原目标模板（保留占位符，跨机器重新展开）
    pub target: String,
    pub sha256: Option<String>,
    pub sensitive: bool,
    /// zip 内路径（文件类）；以 `/` 结尾表示目录树
    pub archive_path: Option<String>,
    /// 环境变量（环境变量类）
    pub env: Option<EnvVar>,
}

/// 迁移包清单
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub schema_version: u32,
    pub created_at: String,
    pub source_host: String,
    pub encrypted: bool,
    pub items: Vec<ManifestItem>,
}

/// 备份完成后的包信息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleInfo {
    pub path: String,
    pub size: u64,
    pub sha256: String,
    pub item_count: usize,
    pub encrypted: bool,
}

/// 敏感信息命中
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensitiveHit {
    pub item_id: String,
    pub pattern: String,
    pub sample: String,
}

/// 还原预览条目
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewItem {
    pub id: String,
    pub category: String,
    pub kind: ItemKind,
    pub target: String,
    pub sensitive: bool,
    pub exists: bool,
    /// add | overwrite | env
    pub action: String,
    pub env: Option<EnvVar>,
}

/// 查看迁移包的结果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InspectResult {
    pub manifest: Manifest,
    pub preview: Vec<PreviewItem>,
}

/// 还原失败项
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreFailure {
    pub item: String,
    pub reason: String,
}

/// 还原报告
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreReport {
    pub restored: Vec<String>,
    pub skipped: Vec<String>,
    pub failed: Vec<RestoreFailure>,
    pub backup_dir: Option<String>,
}

/// 备份请求
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRequest {
    pub selected_ids: Vec<String>,
    #[serde(default)]
    pub custom_dirs: Vec<String>,
    pub passphrase: String,
    pub output_path: String,
}

/// 还原请求
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreRequest {
    pub path: String,
    pub passphrase: String,
    #[serde(default)]
    pub selected_ids: Vec<String>,
}
