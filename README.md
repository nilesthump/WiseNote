# 智记 WiseNote

面向 Windows 个人用户的日志、日程和日／周／月报桌面应用。当前版本为 26.12.0，项目入口为 React、TypeScript 与 Tauri 2。

## 本地开发

在 Windows x64 上安装 Visual Studio C++ Build Tools（含 Windows SDK）、WebView2 和 Rust MSVC 工具链，按 `.node-version` 与 `package.json` 使用项目指定的 Node.js、pnpm 版本。在仓库根目录运行：

```powershell
pnpm install --frozen-lockfile
git config core.hooksPath .githooks
pnpm tauri dev
```

正式安装包由通过验证的 main 提交打版本标签后生成。首版功能、验收用例及当前开发进度见[版本索引](spec/26.12.0/README.md)。
