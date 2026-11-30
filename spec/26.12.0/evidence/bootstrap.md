# INIT · 26.12.0

本任务交付需求、架构、可运行的 Windows 桌面骨架及开发流程。正式发布安装包留到 SHIP。项目所有者在冻结后要求移除文件哈希校验及安装包校验文件，该决定已纳入当前执行口径。

首轮独立审查指出年历选月与月报操作的区别、午夜终点显示，以及返回页面时的状态与文案。修订后的审查覆盖 32 项架构关注点，阻断项为零。多时区国家的地区映射与夏令时切换保留在 CAL、PLAN 的实现验收中。

正式产物生成后的独立核验确认原冻结 PDF 共七页，报告序列图与提交、通知及失败保留旧版的行为一致。开发入口可从根 AGENTS.md 定位到当前任务、冻结文档、写入范围与合入条件。

Windows 本机实测通过前端生产构建、OpenAPI 双端模型检查、Rust Clippy、真实 Tauri IPC 往返测试和 NSIS 打包。启动 release 可执行程序后，Windows UI Automation 读到主窗口“智记 · WiseNote”和由 Rust 返回的“WiseNote · 26.12.0”，随后正常关闭。构建出的当前用户安装包为 `WiseNote_26.12.0_x64-setup.exe`。

`powershell -NoProfile -File scripts/validate.ps1` 是本地与 Windows CI 的共用入口。INIT 的最终合入证据见[项目 PR](https://github.com/nilesthump/WiseNote/pulls?q=is%3Apr+head%3Adev+base%3Amain)。
