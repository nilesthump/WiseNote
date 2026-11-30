# 当前进度 · 26.12.1

本轮领取需求分析及架构设计，基线为 v26.12.0（`518d466`）。[26.12.1 版本索引](../26.12.1/README.md) 收录了 #11–#16 的设计稿和验收用例；下一步是评审目录迁移、报告预算与删除选中配置的建议。各功能的交付状态仍由相应 issue 跟踪。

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
