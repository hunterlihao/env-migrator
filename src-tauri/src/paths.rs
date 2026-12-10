//! 路径占位符展开与还原模板化工具。
//!
//! 迁移包中保存带占位符的路径模板（如 `%USERPROFILE%\.gitconfig`），
//! 在不同机器的用户名/盘符下重新展开，避免硬编码绝对路径。

/// 将 `%VAR%` 形式的环境变量占位符替换为当前系统的真实值。
pub fn expand(template: &str) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        if let Some(end) = after.find('%') {
            let var = &after[..end];
            if !var.is_empty() && var.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                if let Ok(val) = std::env::var(var) {
                    out.push_str(&val);
                    rest = &after[end + 1..];
                    continue;
                }
            }
        }
        out.push('%');
        rest = after;
    }
    out.push_str(rest);
    out
}

/// 将绝对路径中的已知前缀替换回占位符模板，便于跨机器还原。
pub fn templatize(path: &str) -> String {
    // 先匹配更具体的目录，再回退到 USERPROFILE
    let candidates = [
        ("LOCALAPPDATA", std::env::var("LOCALAPPDATA").ok()),
        ("APPDATA", std::env::var("APPDATA").ok()),
        ("USERPROFILE", std::env::var("USERPROFILE").ok()),
    ];
    for (name, val) in candidates {
        if let Some(v) = val {
            if v.is_empty() {
                continue;
            }
            let v_low = v.to_lowercase();
            let p_low = path.to_lowercase();
            if p_low == v_low {
                return format!("%{}%", name);
            }
            if p_low.starts_with(&format!("{}\\", v_low)) || p_low.starts_with(&format!("{}/", v_low)) {
                return format!("%{}%{}", name, &path[v.len()..]);
            }
        }
    }
    path.to_string()
}

/// 展开模板并判断路径是否存在。
pub fn exists(template: &str) -> bool {
    std::path::Path::new(&expand(template)).exists()
}
