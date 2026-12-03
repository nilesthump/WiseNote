# 智记 WiseNote

面向 Windows 个人用户的日志、日程和日／周／月报桌面应用。当前版本为 26.12.1，使用 React、TypeScript 与 Tauri 2。

## 安装与升级

从 [26.12.1 发布页](https://github.com/nilesthump/WiseNote/releases/tag/v26.12.1) 下载 Windows 10/11 x64 安装包。运行后，在安装位置页面保留默认目录，或点击“浏览”选择当前用户可写的文件夹。安装包未签名，缺少 WebView2 时需要联网补装。

从 26.12.0 升级时，请关闭 WiseNote 后运行新版安装包。向导会沿用上次的安装位置，将旧设置带入程序目录的 `settings.toml`。首次启动会把已有模型配置迁入数据库并选中。日志、日程和报告的默认目录为 `%LOCALAPPDATA%\app.wisenote.desktop`。如需更换位置，打开“设置 → 常规 → 数据目录”并应用新路径。迁移后，新记录写入新目录，原数据库保留作恢复副本。

## 本地开发

在 Windows x64 上安装 Visual Studio C++ Build Tools（含 Windows SDK）、WebView2 和 Rust MSVC 工具链，按 `.node-version` 与 `package.json` 使用项目指定的 Node.js、pnpm 版本。在仓库根目录运行：

```powershell
pnpm install --frozen-lockfile
git config core.hooksPath .githooks
pnpm tauri dev
```

正式安装包由通过验证的 main 提交打版本标签后生成。功能与验收记录见 [26.12.1 版本索引](spec/26.12.1/README.md)和[当前进度](spec/progress/CURRENT.md)。

翻译 WiseNote 界面可从[语言包开发说明](docs/language-packs/README.md)取得完整模板，并用最小法语示例验证导入。
