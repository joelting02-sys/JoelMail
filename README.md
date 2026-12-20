# JoelMail Rust

全新独立的纯 Rust 桌面邮箱客户端（`tao` + `wry` + `axum` + `rusqlite` FTS5 + `imap` + `mail-parser` + `lettre`），采用 [`paneloui.com`](https://www.paneloui.com/) **Inset Tray + Floating Raised Split-Sheet** 界面设计。

与原 Go 版 `JoelMail`（`Documents/Projects/joel-mail`）完全隔离，互不影响：
- 安装目录：`%LOCALAPPDATA%\JoelMailRust\JoelMailRust.exe`
- 数据目录：`%LOCALAPPDATA%\com.joel.mail.rust\`（`mail.db` + DPAPI 加密凭证）
- 本地端口：`127.0.0.1:19872`

## 核心特性
- **Panelo UI 全新设计**：左侧托盘栏 + 浮动双栏卡片（邮件列表 + 阅读窗），支持深浅色跟随系统并同步 Windows DWM 标题栏、全局界面大小（小/中/大）、邮件列表密度（紧凑/标准/宽松）、中英文双语与可拖拽分栏。
- **拖拽分类管理**：直接将任意邮箱拖到任意分类（含空分类）或拖回「其他账号」取消分类。
- **账户菜单**：置顶 **`复制这个邮箱`**（位于「立即同步」上方）、同步、编辑、移动分类、删除。
- **一键 OAuth + 自定义域名 MX/TXT 自动识别**：内置 Google / Microsoft 一键 PKCE OAuth 登录，以及 QQ / 163 / 126 / Yeah / 阿里云 / iCloud / Yahoo / Fastmail / Zoho 与实时 DoH MX/TXT 识别（对无 MX 的企业/政府子域给出精准提示）。
- **低内存托盘模式**：关闭窗口默认最小化到系统托盘并销毁 WebView2 进程，仅留轻量化 Rust 后台收信。
- **本地安全与检索**：密码与 OAuth Token 使用 Windows DPAPI 加密存储；SQLite WAL + FTS5 全文检索；HTML 邮件沙盒 iframe + 远程图片默认拦截 + 深色反色滤镜。

## 构建与运行

```powershell
powershell -ExecutionPolicy Bypass -File "scripts/build-windows.ps1"
```

构建脚本会从环境变量（或本地 `..\joel-mail\.env.local`，仅编译期读取且不打印、不入库）静默注入 OAuth Client ID / Secret。
