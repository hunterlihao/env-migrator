# EnvMigrator（env-migrator）

> 便携、加密的 Windows 开发环境 / AI 工具配置迁移工具 —— 换机器时，把散落在各处的配置打包成一个加密文件带走。

- **一个 `.envmig` 文件**：勾选要带走的东西，打包成单个迁移包（可设口令加密）
- **加密可靠**：Argon2id 派生密钥 + ChaCha20-Poly1305 AEAD，口令不落盘
- **敏感项有提示**：SSH 私钥、npm token、Maven 凭据这类内容会被标记为敏感，勾选时明确提醒
- **零安装**：Tauri v2 打包成单 exe，便携目录，拷到 U 盘即可

## 能迁移什么

**AI 工具配置**

| 项 | 位置 |
|---|---|
| Trae / Trae CN 用户配置 | `%USERPROFILE%\.trae`、`%USERPROFILE%\.trae-cn` |
| Trae / Trae CN 应用数据 | `%APPDATA%\Trae`、`%APPDATA%\Trae CN` |
| Cursor 用户配置 / 应用数据 | `%USERPROFILE%\.cursor`、`%APPDATA%\Cursor` |
| Claude 用户配置 / 应用数据（含 MCP 配置） | `%USERPROFILE%\.claude`、`%APPDATA%\Claude` |
| Continue 配置 | `%USERPROFILE%\.continue` |
| Ollama 配置（模型体积大，默认不选） | `%USERPROFILE%\.ollama` |

**开发配置**

`.gitconfig` · `.npmrc` · `.ssh`（含私钥） · `.cargo\config.toml` · `.m2\settings.xml` · `.gradle\gradle.properties` · `pip.ini` · PowerShell 7 / Windows PowerShell 配置文件

**环境变量**

`HKEY_CURRENT_USER\Environment` 下的用户环境变量（全部）

## 使用流程

四步，全程在一个窗口里：

1. **选择**：从清单里勾选要迁移的项，也可以额外添加自定义目录
2. **检查**：扫描勾选内容里的敏感文件，确认要带走什么
3. **备份**：设置口令 → 生成 `.envmig` 加密迁移包
4. **还原**：在新机器上选择迁移包 + 输入口令 → 预览内容 → 还原，结束后给出还原报告

还原到系统级环境变量需要管理员权限，程序会检测并在必要时提示以管理员身份重启。

## 技术栈

| 层 | 选型 |
|---|---|
| 桌面壳 | Tauri v2 |
| 后端 | Rust：`argon2`、`chacha20poly1305`、`zip`、Windows 注册表 API |
| 前端 | React 19 + TypeScript + Vite |

## 构建

需要 Node 18+、Rust stable、[Tauri 前置依赖](https://tauri.app/start/prerequisites/)：

```bash
npm install
npx tauri dev      # 开发
npx tauri build    # 产出便携 exe
```

## 迁移包格式

```
MAGIC(8) || salt(16) || nonce(12) || ciphertext
```

明文部分是 zip 容器：`manifest.json` + 各配置项内容。口令只在内存中参与 Argon2id 派生，不写入迁移包。

## 注意事项

- 迁移包含**敏感信息**（私钥、token、凭据）。请用口令加密，并把 `.envmig` 当作机密文件保管。
- 还原是覆盖式写入，重要配置建议先备份。
- 仅在 Windows 10/11 上验证过。
- exe 未做代码签名，首次运行可能被 SmartScreen 拦一下：点「更多信息」→「仍要运行」。

## 许可

[MIT](LICENSE)
