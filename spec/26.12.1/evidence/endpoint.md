# #13 模型端点地址

领取基线为 #11 的远端 main 合入提交 `0769768`。本次通过生产设置和报告 IPC，使用临时 TOML、SQLite、合成日志及回环 HTTP 服务验收。[原问题与请求级对照](https://github.com/nilesthump/WiseNote/issues/13) · [交付 PR 与合入提交](https://github.com/nilesthump/WiseNote/pull/21) · [windows-validation](https://github.com/nilesthump/WiseNote/pull/21/checks)

## 操作与观察

1. 以回环主机测试空路径、有尾斜杠的根地址、`/v1/`、`/custom/v1` 和 `/custom/v1/chat/completions/`。保存后重开设置，核对分别显示根地址或对应前缀。将已有完整地址作为旧配置读入，重复同一组调用。
2. 显式填模型名，生成一次报告，核对只收到 `POST <前缀>/chat/completions`。模型名留空并返回唯一模型，再次生成，核对先收到 `GET <前缀>/models`，再收到相同前缀的对话请求。返回零个或多个模型时应提示填写模型名，终止此次生成。
3. 输入含凭据、查询串或片段的 URL，分别核对保存失败、旧地址可读及中英文提示。用正确路径分别返回认证错误和模型不存在，检查应用保留相应错误原因。

## 实测结果

下表省略相同的回环主机和随机端口。每种输入均生成两次日报。显式模型只发 POST，模型留空时先发 GET，再使用唯一发现的模型发 POST。共收到 7 个 GET、14 个 POST，日报修订由 1 连续递增至 14。[设置读回与报告请求断言](../../../src-tauri/src/report_ipc_tests.rs)

| 输入路径 | 读回的 API 前缀 | 发现请求路径 | 对话请求路径 |
| --- | --- | --- | --- |
| 空路径、`/`、`/chat/completions` | 根地址 | `/models` | `/chat/completions` |
| `/v1/` | `/v1` | `/v1/models` | `/v1/chat/completions` |
| `/custom/v1`、`/custom/v1/chat/completions/` | `/custom/v1` | `/custom/v1/models` | `/custom/v1/chat/completions` |
| 26.12.0 格式的 TOML 中已有 `/custom/v1/chat/completions/`，首次调用前未编辑 | `/custom/v1` | `/custom/v1/models` | `/custom/v1/chat/completions` |

含凭据、查询串、片段及非 HTTP(S) 地址均保存失败，原 TOML 字节保持一致。另验证了 IPv6 和非默认端口、含转义字符的代理前缀，以及路径中间出现 `/chat/completions` 的情形。[设置用例](../../../src-tauri/src/model_settings.rs)

发现零个或多个模型时，应用提示填写模型名称并停止。正确对话路径返回 401 或 404 时，分别给出认证失败或地址／模型不存在的原因。中英文测试核对了 HTTP 状态码及发现失败时的组合提示。[传输用例](../../../src-tauri/src/llm/tests.rs) · [翻译用例](../../../scripts/language.test.mjs)

Windows Edge 设置页测试验证了保存失败保留草稿与原配置、重试后显示归一化前缀、重新打开 API-KEY 页仍显示该前缀。本地 Windows 通过 39 项前端测试、53 项 Rust 测试、生产前端构建、Rust 格式检查和 Clippy。[设置页用例](../../../scripts/model-settings.test.mjs)
