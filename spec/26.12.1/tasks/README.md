# 26.12.1 任务清单

本版以已发布的 26.12.0 为升级起点。每行由一个开发会话领取，以一个 `dev → main` PR 交付。表中依赖指应先合入的任务。版本基线合入后先领取 #11，#12 和 #16 可在单项任务交接时独立领取。领取、在途和合入状态统一记在[当前进度](../../progress/CURRENT.md)。

| 任务 | 依赖 | 可独立验证的交付结果 |
| --- | --- | --- |
| 版本基线与任务分配 | [设计审核 PR #18](https://github.com/nilesthump/WiseNote/pull/18) | 冻结需求、正式架构、图及 PDF 可从版本索引打开，六项需求逐项对应 issue、依赖和验收入口。[基线验收](../evidence/bootstrap.md) |
| [#11 数据目录与启动恢复](https://github.com/nilesthump/WiseNote/issues/11) | 版本基线 | 从 EXE 同目录加载配置，文件缺失时由安装器补齐。迁移含既有数据的 SQLite 库，覆盖重启、覆盖升级、目标冲突和中断恢复。源库保留作恢复副本。[目录与配置验收](../evidence/storage.md) |
| [#13 模型端点地址](https://github.com/nilesthump/WiseNote/issues/13) | 版本基线 | 根地址、代理前缀和完整对话地址正确导出模型发现与对话 URL。回环端点核对请求行，覆盖显式模型、自动发现和旧配置。[端点验收](../evidence/endpoint.md) |
| [#15 多凭据与选中配置](https://github.com/nilesthump/WiseNote/issues/15) | #11、#13 | 旧 TOML 凭据迁到活动库仅一次。验证命名、脱敏、免密、互斥选择、重启、显式删除及实际请求，删除选中项后清空选择。[凭据验收](../evidence/credentials.md) |
| [#14 报告流式生成与纠错](https://github.com/nilesthump/WiseNote/issues/14) | #15 | 同一任务固定素材和模型配置，按 SSE 增量收齐 HTML 后校验整篇。验证 95%／100% 输入边界、每项任务最多三次额外网络重试、七路并发与成功只保存一个修订。[报告验收](../evidence/reports.md) |
| [#12 侧栏露珠与桌面通知](https://github.com/nilesthump/WiseNote/issues/12) | 版本基线 | 露珠采用逆光银边，通知采用清透水膜。验证触点破裂、单次激活、跨屏随机起点和清理，并核对设置窗口共用外壳。[桌面交互验收](../evidence/bubbles.md) |
| [#16 语言包开发说明](https://github.com/nilesthump/WiseNote/issues/16) | 版本基线 | 根 README 一次点击到达开发说明。验证完整可填键模板、占位符与最小法语示例的导入、切换和原文回退。[语言包验收](../evidence/language.md) |
| SHIP 安装升级与发布 | #11–#16 全部合入 | 核对最终词表与各功能验收证据，从 26.12.0 实际覆盖升级后检查数据、配置和报告。按既有流程从受检 main 提交发布 Windows NSIS 安装包。[发布验收](../evidence/ship.md) |

领取时将任务和基线提交写入进度。交付时记录测试结果、必需的 `windows-validation`、PR 与远端 main 合入提交，再移交下一项。[已审核验收用例](../Requirement&Design.md#验收用例) · [交付流程](../../governance/WORKFLOW.md)
