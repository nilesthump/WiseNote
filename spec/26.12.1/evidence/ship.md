# SHIP · 26.12.1 安装升级与发布

[SHIP PR #26](https://github.com/nilesthump/WiseNote/pull/26) 从 #16 合入后的远端 main 提交 `ec679e4` 领取。升级起点为[已发布的 v26.12.0](https://github.com/nilesthump/WiseNote/releases/tag/v26.12.0)，安装包为 `WiseNote-v26.12.0-windows-x64-setup.exe`，共 6,124,956 字节，SHA-256 为 `8f201b585c46026d564586d7e709702c145002107eea696484c6b4e934fa6af4`。升级测试在运行旧安装包前校验摘要。

## 六项功能交接

以下合入提交均在领取基线的 main 历史中。六个 PR 的 `windows-validation` 均已通过。

| 功能与验收记录 | PR／main 合入提交 | 已核对的结果 |
| --- | --- | --- |
| [#11 数据目录与启动恢复](storage.md) | [#20](https://github.com/nilesthump/WiseNote/pull/20) · `0769768` | 迁移保留源库；重启后新增日志与报告修订只进入目标库。 |
| [#13 模型端点](endpoint.md) | [#21](https://github.com/nilesthump/WiseNote/pull/21) · `9613b84` | 七组新旧地址完成 7 次模型发现和 14 次对话。 |
| [#15 多凭据](credentials.md) | [#22](https://github.com/nilesthump/WiseNote/pull/22) · `db8a1b1` | 旧配置只导入一次。在途任务沿用发起时的配置，重启后新任务使用新选择。 |
| [#14 报告流式生成与纠错](reports.md) | [#23](https://github.com/nilesthump/WiseNote/pull/23) · `23391fe` | 验证 95% 与 100% 的输入边界、跨轮累计三次重试、七路并发和成功只保存一次修订。 |
| [#12 露珠与通知](bubbles.md) | [#24](https://github.com/nilesthump/WiseNote/pull/24) · `dda2ed0` | 单屏 WebView2 核对点击破膜、关闭和设置切页。跨屏坐标、DPI 与边缘放置使用双屏模拟。 |
| [#16 语言包](language.md) | [#25](https://github.com/nilesthump/WiseNote/pull/25) · `ec679e4` | 安装版导入完整模板与最小法语包，参数替换成功，同页显示 `Langue` 与“常规”。 |

候选源码上重新运行语言目录与语言行为测试，8 项全部通过。完整模板与最终词表均为 261 个键，无缺键、多余键；34 个键含具名参数，名称及出现次数一致。[键集与占位符断言](../../../scripts/language-catalog.test.mjs) · [语言行为断言](../../../scripts/language.test.mjs)

## 安装与升级

本地验证通过格式、生成模型一致性、前端构建和 48 项前端测试，Rust 格式、Clippy、69 项 Rust 测试及发布门禁回归也已通过。前端、Rust 包及锁文件、Tauri 配置均为 26.12.1。重新构建的本地 x64 NSIS 候选包为 6,219,342 字节，PE 文件版本与产品版本均为 26.12.1。

实际安装在 GitHub 托管的空白 Windows 账户中执行。新装与从旧版升级使用同一次构建的候选包，具体测试路径和观察值见 [PR 的 Windows 检查日志](https://github.com/nilesthump/WiseNote/pull/26/checks)。

| 安装场景 | 安装程序与已安装应用的验收断言 |
| --- | --- |
| 新装与修复 | 通过向导选择含中文和空格的“自选 安装目录”，比较 EXE 旁的默认配置与仓库模板。首次启动后创建日志，移走配置，重启并读回正文，核对恢复后的配置摘要。 |
| 26.12.0 覆盖升级 | 在旧版建立日志、日程、第 3 版日报、日本地区与东京时区、已选法语包，以及受当前账户 DPAPI 保护的模型凭据。升级后读回日志，打开日报阅读窗核对修订与正文，检查地区和语言设置。 |
| 迁移与再次覆盖 | 从设置选择“迁移 数据”，新增第 2 条日志，再次覆盖安装并重开日报。源库只保留第 1 条日志，目标库含两条；两库的日程、日报第 3 版和唯一已选模型配置一致，密文摘要与旧版相同。 |

本地复验可在两个空白的 Windows 测试账户分别运行 `pwsh -File scripts/test-installed-app.ps1 -DisposableProfile`（升级）与 `pwsh -File scripts/test-installed-app.ps1 -DisposableProfile -FreshInstall`（新装）。两个账户均需能访问源码和候选安装包。[安装验收入口](../../../scripts/test-installed-app.ps1)

## 发布核对

[发布工作流](../../../.github/workflows/release.yml) 校验标签与受检 main 提交、比对版本，再从该提交重建并发布唯一的 x64 NSIS 安装包。实际发布运行、标签提交、资产名称、大小与摘要记录在 [SHIP PR 的交付记录](https://github.com/nilesthump/WiseNote/pull/26)及 [v26.12.1 发布页](https://github.com/nilesthump/WiseNote/releases/tag/v26.12.1)。
