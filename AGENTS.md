# WiseNote 开发约定

1. 读取 [当前进度](spec/progress/CURRENT.md) 与[版本索引](spec/26.12.1/README.md)，确认正在进行的任务及依赖。
2. 阅读版本索引中的冻结需求、架构和任务验收条件。正式架构由 `spec/architecture/CURRENT` 指向；保留带批注的原始需求用于追溯。
3. 按[写入范围](spec/governance/WRITE_SCOPE.md)及[交付流程](spec/governance/WORKFLOW.md)在同一工作目录使用 `dev`。仅保留 `main` 和 `dev`。
4. 每个开发会话领取并交付任务清单中的一项。每个函数负责一项职责，每条调用链中的同一属性只校验一次。提交以可独立验证的功能点为粒度，标题按交付流程使用 `feat:`、`fix:`、`chore:`、`docs:` 等类型前缀。
5. 在一个 `dev → main` PR 中提交本任务的实现、测试和进度记录。确认 GitHub 必需检查通过、PR 已合并并核对远端提交后结束该任务。
