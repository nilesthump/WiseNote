# 26.12.1 版本基线与任务分配

本次任务从已审核设计的远端 main 提交 `2608f68` 领取。首版安装与运行的对照依据是 [v26.12.0 发布记录](https://github.com/nilesthump/WiseNote/releases/tag/v26.12.0)。

## 已有证据

- [PR #17](https://github.com/nilesthump/WiseNote/pull/17) 整理了六条 issue 及所有者评论，保留了 26.12.0 的原始批注稿。
- [PR #18](https://github.com/nilesthump/WiseNote/pull/18) 收入四条评审批注和后续确认，修订需求、设计和验收用例。该设计提交的 [Windows 检查](https://github.com/nilesthump/WiseNote/actions/runs/46809833157/job/143217568070) 已通过。
- 2026-12-02 核对 GitHub 时，#11–#16 均开放，无指定负责人。实施按[任务清单](../tasks/README.md)逐项领取，当前状态见[进度](../../progress/CURRENT.md)。

## 本次基线的核对范围

按[审核原稿](../Requirement&Design.md)逐项对照[冻结需求](../requirements/REQUIREMENTS.md)、[架构输入](../architecture/DESIGN.md)及[正式架构](../../architecture/v26.12.1/ARCHITECTURE.md)。重点核对配置恢复的调用次数、源库保留、凭据选择、整篇 HTML 校验与预算、主窗所在屏幕，以及完整语言包键目录。功能测试、升级实测和发布结果由各任务在自己的验收记录中填写。

独立审阅逐项核对了六条 issue 与任务依赖。正式架构的四页 PDF 已逐页渲染，正文与 Markdown 对照一致，四个章节书签分别定位到对应页面。报告时序图由 PlantUML 源文件生成，标明正常接收、中断重发和成功提交的顺序。PDF 中的中文标题链接经编码修正后，已复核目标章节、页面与文字。[正式 PDF](../../architecture/v26.12.1/ARCHITECTURE.pdf) · [产物清单](../../architecture/v26.12.1/manifest.yaml)
