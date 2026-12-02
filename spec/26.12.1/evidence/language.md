# #16 语言包开发说明

验收版本为 WiseNote 26.12.1，领取基线为 [PR #24](https://github.com/nilesthump/WiseNote/pull/24) 合入的 `dda2ed0`。在[仓库 README](../../../README.md) 点击“语言包开发说明”，相对链接 `docs/language-packs/README.md` 直接打开[贡献者说明](../../../docs/language-packs/README.md)。说明提供[完整模板](../../../docs/language-packs/template.json)与[最小法语包](../../../docs/language-packs/fr.json)。

## 键与占位符

| 核对项目 | 26.12.1 实测 |
| --- | --- |
| 合并内置词表与模板逐键比较 | 共 261 个键，模板缺键 0、多余键 0。保留内置词表中沿用的旧版诊断文案。 |
| 比较中文键、模板值及英文译文中的具名占位符 | 34 条含参数，名称及出现次数差异为 0。模板用原文预填，每条译文均非空。 |
| 对照运行时入口 | 核对界面标签、无障碍名称、设置标签、后端诊断及动态生成的日／周／月报“查看”和“生成”动作。静态测试另比对直接传入翻译函数的字面键与参数名；路径、标题、日期和系统错误详情作为实参。 |
| 复制说明中的最小示例 | JSON 与 `fr.json` 解析结果一致，只有“界面语言”一条译文。真实 Tauri 命令成功导入两份 JSON，切换并从设置读回选中的 `fr`。 |

[键集与占位符测试](../../../scripts/language-catalog.test.mjs) · [诊断与插值测试](../../../scripts/language.test.mjs) · [Tauri 命令验收](../../../src-tauri/src/main.rs)

## 安装应用验收

使用 26.12.1 Windows x64 NSIS 安装包，在独立的测试产品名、应用标识和数据目录下启动 WebView2 设置窗口。

1. 复制完整模板，将语言标识和名称改为 `fr-BE`、`Français (Belgique)`，把“当前目录：{path}”的译文改成 `Dossier actuel : {path}`。通过常规页的文件输入控件导入副本并选中该语言，核对选中值及应用语言均为 `fr-BE`。在目录输入框临时添一个字符，下方显示 `Dossier actuel : H:\WiseNote\src-tauri\target\language-be-qa\data`，对应仍在使用的数据目录。
2. 原样导入最小示例 `fr.json`，再在选择器选中 `Français`。选择器的可见标签和无障碍名称均为 `Langue`，同页标题和侧栏仍显示“常规”。

![安装后的设置窗口同时显示 Langue、Français 和常规](language-fr.png)

本地通过 48 项前端测试、69 项 Rust 测试、前端生产构建、格式与生成模型检查、Clippy 和发布门禁。[任务 PR 与远端合入记录](https://github.com/nilesthump/WiseNote/pull/25) · [Windows 必需检查](https://github.com/nilesthump/WiseNote/pull/25/checks)
