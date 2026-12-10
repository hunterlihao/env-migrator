use crate::model::{CatalogItem, ItemKind};
use crate::paths;

struct Def {
    id: &'static str,
    category: &'static str,
    label: &'static str,
    description: &'static str,
    kind: ItemKind,
    template: &'static str,
    sensitive: bool,
    default_selected: bool,
}

/// 内置采集项目录。`template` 使用 `%USERPROFILE%` / `%APPDATA%` / `%LOCALAPPDATA%` 占位符。
const DEFS: &[Def] = &[
    // ---------------- AI 工具配置 ----------------
    Def { id: "trae-user", category: "ai", label: "Trae 用户配置", description: "%USERPROFILE%\\.trae 目录", kind: ItemKind::File, template: "%USERPROFILE%\\.trae", sensitive: false, default_selected: true },
    Def { id: "trae-cn-user", category: "ai", label: "Trae CN 用户配置", description: "%USERPROFILE%\\.trae-cn 目录", kind: ItemKind::File, template: "%USERPROFILE%\\.trae-cn", sensitive: false, default_selected: true },
    Def { id: "trae-appdata", category: "ai", label: "Trae 应用数据", description: "%APPDATA%\\Trae", kind: ItemKind::File, template: "%APPDATA%\\Trae", sensitive: false, default_selected: true },
    Def { id: "trae-cn-appdata", category: "ai", label: "Trae CN 应用数据", description: "%APPDATA%\\Trae CN", kind: ItemKind::File, template: "%APPDATA%\\Trae CN", sensitive: false, default_selected: true },
    Def { id: "cursor-appdata", category: "ai", label: "Cursor 应用数据", description: "%APPDATA%\\Cursor", kind: ItemKind::File, template: "%APPDATA%\\Cursor", sensitive: false, default_selected: true },
    Def { id: "cursor-user", category: "ai", label: "Cursor 用户配置", description: "%USERPROFILE%\\.cursor", kind: ItemKind::File, template: "%USERPROFILE%\\.cursor", sensitive: false, default_selected: true },
    Def { id: "claude-appdata", category: "ai", label: "Claude 应用数据", description: "%APPDATA%\\Claude（含 MCP 配置）", kind: ItemKind::File, template: "%APPDATA%\\Claude", sensitive: true, default_selected: true },
    Def { id: "claude-user", category: "ai", label: "Claude 用户配置", description: "%USERPROFILE%\\.claude", kind: ItemKind::File, template: "%USERPROFILE%\\.claude", sensitive: true, default_selected: true },
    Def { id: "continue-user", category: "ai", label: "Continue 配置", description: "%USERPROFILE%\\.continue", kind: ItemKind::File, template: "%USERPROFILE%\\.continue", sensitive: true, default_selected: true },
    Def { id: "ollama-user", category: "ai", label: "Ollama 配置", description: "%USERPROFILE%\\.ollama（模型体积大，谨慎勾选）", kind: ItemKind::File, template: "%USERPROFILE%\\.ollama", sensitive: false, default_selected: false },
    // ---------------- 开发工具配置 ----------------
    Def { id: "gitconfig", category: "dev", label: "Git 全局配置", description: "%USERPROFILE%\\.gitconfig", kind: ItemKind::File, template: "%USERPROFILE%\\.gitconfig", sensitive: false, default_selected: true },
    Def { id: "npmrc", category: "dev", label: "npm 配置", description: "%USERPROFILE%\\.npmrc（可能含 token）", kind: ItemKind::File, template: "%USERPROFILE%\\.npmrc", sensitive: true, default_selected: true },
    Def { id: "ssh", category: "dev", label: "SSH 密钥与配置", description: "%USERPROFILE%\\.ssh（含私钥，敏感）", kind: ItemKind::File, template: "%USERPROFILE%\\.ssh", sensitive: true, default_selected: true },
    Def { id: "cargo-config", category: "dev", label: "Cargo 配置", description: "%USERPROFILE%\\.cargo\\config.toml", kind: ItemKind::File, template: "%USERPROFILE%\\.cargo\\config.toml", sensitive: false, default_selected: true },
    Def { id: "m2-settings", category: "dev", label: "Maven settings", description: "%USERPROFILE%\\.m2\\settings.xml（可能含凭据）", kind: ItemKind::File, template: "%USERPROFILE%\\.m2\\settings.xml", sensitive: true, default_selected: true },
    Def { id: "gradle-props", category: "dev", label: "Gradle 属性", description: "%USERPROFILE%\\.gradle\\gradle.properties", kind: ItemKind::File, template: "%USERPROFILE%\\.gradle\\gradle.properties", sensitive: true, default_selected: true },
    Def { id: "pip-ini", category: "dev", label: "pip 配置", description: "%APPDATA%\\pip\\pip.ini", kind: ItemKind::File, template: "%APPDATA%\\pip\\pip.ini", sensitive: true, default_selected: true },
    Def { id: "ps-profile", category: "dev", label: "PowerShell 7 配置", description: "%USERPROFILE%\\Documents\\PowerShell\\Microsoft.PowerShell_profile.ps1", kind: ItemKind::File, template: "%USERPROFILE%\\Documents\\PowerShell\\Microsoft.PowerShell_profile.ps1", sensitive: false, default_selected: true },
    Def { id: "ps-profile-legacy", category: "dev", label: "Windows PowerShell 配置", description: "%USERPROFILE%\\Documents\\WindowsPowerShell\\Microsoft.PowerShell_profile.ps1", kind: ItemKind::File, template: "%USERPROFILE%\\Documents\\WindowsPowerShell\\Microsoft.PowerShell_profile.ps1", sensitive: false, default_selected: true },
    // ---------------- 系统环境变量 ----------------
    Def { id: "env-user", category: "env", label: "用户环境变量（全部）", description: "HKEY_CURRENT_USER\\Environment", kind: ItemKind::EnvVar, template: "HKEY_CURRENT_USER\\Environment", sensitive: false, default_selected: true },
];

/// 构建采集项目录，并解析每项的真实路径与存在性。
pub fn build_catalog() -> Vec<CatalogItem> {
    DEFS.iter()
        .map(|d| {
            let resolved = if d.kind == ItemKind::File {
                paths::expand(d.template)
            } else {
                d.template.to_string()
            };
            let exists = if d.kind == ItemKind::File {
                paths::exists(d.template)
            } else {
                true
            };
            CatalogItem {
                id: d.id.to_string(),
                category: d.category.to_string(),
                label: d.label.to_string(),
                description: d.description.to_string(),
                kind: d.kind,
                source: d.template.to_string(),
                resolved,
                sensitive: d.sensitive,
                default_selected: d.default_selected,
                exists,
            }
        })
        .collect()
}
