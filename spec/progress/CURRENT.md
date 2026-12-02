# 当前进度 · 26.12.1

## 任务分配

版本基线与任务分配承接 [PR #18](https://github.com/nilesthump/WiseNote/pull/18) 的 main 合入提交 `2608f68`。本轮交付[冻结需求与架构入口](../26.12.1/README.md)、[任务清单](../26.12.1/tasks/README.md)和[基线验收记录](../26.12.1/evidence/bootstrap.md)。

**#11 数据目录与启动恢复** 由 [PR #20](https://github.com/nilesthump/WiseNote/pull/20) 交付，领取基线为 [PR #19](https://github.com/nilesthump/WiseNote/pull/19) 的远端 main 合入提交 `3c7fcdd`。本地 Windows 已通过 38 项前端测试、51 项 Rust 测试及 x64 NSIS 构建。[数据目录与修复验收](../26.12.1/evidence/storage.md) · [必需检查](https://github.com/nilesthump/WiseNote/pull/20/checks) · [合入记录](https://github.com/nilesthump/WiseNote/pull/20)

**#13 模型端点地址** 由 [PR #21](https://github.com/nilesthump/WiseNote/pull/21) 交付，领取基线为 #11 的远端 main 合入提交 `0769768`。本地 Windows 通过 39 项前端测试和 53 项 Rust 测试，七组新旧地址通过回环服务生成 14 次日报。[端点验收](../26.12.1/evidence/endpoint.md) · [必需检查](https://github.com/nilesthump/WiseNote/pull/21/checks) · [远端合入记录](https://github.com/nilesthump/WiseNote/pull/21)

**#15 多凭据与选中配置** 由 [PR #22](https://github.com/nilesthump/WiseNote/pull/22) 交付，领取基线为 #13 的远端 main 合入提交 `9613b84`。本地通过 39 项前端测试、60 项 Rust 测试及 x64 NSIS 打包。双端点验收确认在途报告沿用原凭据，重启后新调用使用切换后的配置。[凭据验收](../26.12.1/evidence/credentials.md) · [必需检查](https://github.com/nilesthump/WiseNote/pull/22/checks) · [远端合入记录](https://github.com/nilesthump/WiseNote/pull/22)

**#14 报告流式生成与纠错** 由 [PR #23](https://github.com/nilesthump/WiseNote/pull/23) 交付，领取基线为 #15 的远端 main 合入提交 `db8a1b1`。本地通过 40 项前端测试和 69 项 Rust 测试。回环验收覆盖完整输入的 95% 与 100% 边界、跨轮累计三次网络重试、双窗共享任务，以及三个报告周期成功后各新增一个修订。[报告验收](../26.12.1/evidence/reports.md) · [必需检查](https://github.com/nilesthump/WiseNote/pull/23/checks) · [远端合入记录](https://github.com/nilesthump/WiseNote/pull/23)

**#12 侧栏露珠与桌面通知** 由 [PR #24](https://github.com/nilesthump/WiseNote/pull/24) 交付，领取基线为 #14 的远端 main 合入提交 `23391fe`。按所有者反馈将露珠破裂、通知破膜和上飘调至原速的 0.65 倍。本地通过 44 项前端和 69 项 Rust 测试、x64 NSIS 打包，并在 WebView2 中核对了通知关闭与同窗设置切页。[实际速度回放与双屏模拟样本](../26.12.1/evidence/bubbles.md) · [必需检查](https://github.com/nilesthump/WiseNote/pull/24/checks) · [远端合入记录](https://github.com/nilesthump/WiseNote/pull/24)

**#16 语言包开发说明** 由 [PR #25](https://github.com/nilesthump/WiseNote/pull/25) 交付，领取基线为 #12 的远端 main 合入提交 `dda2ed0`。完整模板含 261 个键，其中 34 条带具名占位符。安装版成功导入完整模板与最小法语包，验证了实际路径替换，以及 `Langue` 与“常规”同屏显示。本地通过 48 项前端测试与 69 项 Rust 测试。[语言包验收](../26.12.1/evidence/language.md) · [必需检查](https://github.com/nilesthump/WiseNote/pull/25/checks) · [远端合入记录](https://github.com/nilesthump/WiseNote/pull/25)

**SHIP 安装升级与发布** 由 [PR #26](https://github.com/nilesthump/WiseNote/pull/26) 跟踪，领取基线为 #16 合入后的远端 main 提交 `ec679e4`。本地通过 48 项前端测试、69 项 Rust 测试及 x64 NSIS 构建。新装、26.12.0 覆盖升级和迁移后的重开由两个独立 Windows 账户验收。此项为 26.12.1 清单的最后一项，发布提交与资产以 [v26.12.1 正式发布记录](https://github.com/nilesthump/WiseNote/releases/tag/v26.12.1) 为准。[安装升级验收](../26.12.1/evidence/ship.md) · [必需检查](https://github.com/nilesthump/WiseNote/pull/26/checks)

## 设计审核记录

[PR #17](https://github.com/nilesthump/WiseNote/pull/17) 已交付基于 v26.12.0 的 26.12.1 评审稿。本次文档任务承接其合入提交 `55375ae`，落实项目所有者 2026-12-02 的四条批注。报告采用 SSE 分段接收、本地整篇校验。配置缺失交给安装器恢复。语言包说明须提供完整键模板。设置窗口按无边框外壳与业务内容组合。

项目所有者已确认迁移后保留源库、输入恰好 100% 时允许最后一轮、三次额外网络重试按生成任务累计，以及删除选中配置后清空选择。[26.12.1 版本索引](../26.12.1/README.md) 提供已审核的设计和验收入口。下一项实施从 #11 数据目录及启动恢复开始，各功能状态由对应 issue 跟踪。

文档验收已逐项核对 6 条 issue 正文及评论、版本索引和源码链接，并解析了法语示例 JSON。26.12.0 审核原稿与发布版本逐字比对，仅改动了移位后的相对链接。仓库 pre-commit 的格式与模型一致性检查通过。

## 26.12.0 交接记录

26.12.0 的最后一项任务是 [SHIP 安装升级与发布](../26.12.0/evidence/ship.md)，领取基线为 RPT 的远端 main 合入提交 `57eba3e`。安装目录选择、覆盖升级和版本门禁由 [PR #10](https://github.com/nilesthump/WiseNote/pull/10) 交付。版本交接以 [v26.12.0 正式发布记录](https://github.com/nilesthump/WiseNote/releases/tag/v26.12.0) 为准。

INIT 已完成。[PR #1](https://github.com/nilesthump/WiseNote/pull/1) 的 Windows CI 通过，远端 main 已包含合入提交 `a0b187d`。

LOG 已完成。[PR #2](https://github.com/nilesthump/WiseNote/pull/2) 的 `windows-validation` 通过，已核对远端 main 包含合入提交 `b98b2d2`。[本地日志验收记录](../26.12.0/evidence/log.md)

CAL 已完成。[PR #3](https://github.com/nilesthump/WiseNote/pull/3) 的 `windows-validation` 通过，已核对远端 main 包含合入提交 `786aa30`。[日历验收记录](../26.12.0/evidence/calendar.md)

PLAN 日程已完成。[PR #4](https://github.com/nilesthump/WiseNote/pull/4) 的 `windows-validation` 通过，已核对远端 main 包含合入提交 `afaf814`。

主日历预览修正已完成。[PR #5](https://github.com/nilesthump/WiseNote/pull/5) 的 `windows-validation` 通过，已核对远端 main 包含合入提交 `40b17af`。[日程布局验收](../26.12.0/evidence/schedule.md)

侧栏碰撞修正已随 [PR #6](https://github.com/nilesthump/WiseNote/pull/6) 合入，远端 main 已包含 `b7d83cf`。验收见[侧栏动效记录](../26.12.0/evidence/calendar.md)。

[PREF 常规设置与日历数据](../26.12.0/evidence/preferences.md) 已随 [PR #7](https://github.com/nilesthump/WiseNote/pull/7) 合入。已核对远端 main 包含合入提交 `bbcb125`。

[LLM 模型与传输](../26.12.0/evidence/llm.md) 由 [PR #8](https://github.com/nilesthump/WiseNote/pull/8) 交付，包含模型设置、DPAPI 密钥恢复、兼容端点调用、同周期请求合并、七路并发及输入输出限额。本地八项验证通过，含 36 项前端测试、32 项 Rust 测试及 Windows x64 NSIS 打包。后续任务为 [RPT 日／周／月报](../26.12.0/tasks/README.md)。

[RPT 日／周／月报](../26.12.0/evidence/reports.md) 由 [PR #9](https://github.com/nilesthump/WiseNote/pull/9) 交付，包含按日历与选定时区取材、合并同周期生成请求、事务保存修订、独立窗口离线阅读，以及本轮指定的应用图标。下一项为 [SHIP 安装升级与发布](../26.12.0/tasks/README.md)，在 RPT 合并后领取。
