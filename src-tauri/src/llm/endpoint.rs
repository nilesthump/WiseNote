use super::{Completion, ReportKey, stream};
use crate::database::error;
use crate::model_settings::ModelConfig;
use crate::models::StorageError;
use reqwest::{Client, RequestBuilder, Response};
use serde::Serialize;
use serde_json::{Value, json};
use tiktoken_rs::bpe_for_model;

const INPUT_LIMIT: usize = 512 * 1024;
pub(super) const OUTPUT_LIMIT: usize = 256 * 1024;
const NETWORK_RETRIES: usize = 3;

#[derive(Debug)]
pub(super) enum AttemptError {
    Network,
    Fatal(StorageError),
}

async fn retry_network<T, F: Future<Output = Result<T, AttemptError>>>(
    remaining: &mut usize,
    attempt: impl Fn() -> F,
) -> Result<T, StorageError> {
    loop {
        match attempt().await {
            Ok(result) => return Ok(result),
            Err(AttemptError::Fatal(reason)) => return Err(reason),
            Err(AttemptError::Network) if *remaining > 0 => *remaining -= 1,
            Err(AttemptError::Network) => return Err(error("HTTP", "网络异常，已自动重试 3 次")),
        }
    }
}

fn status_error(status: u16, body: &Value) -> StorageError {
    let detail = match (status, body.pointer("/error/code").and_then(Value::as_str)) {
        (400 | 422, Some("context_length_exceeded" | "max_tokens_exceeded")) => {
            "模型端点的上下文或输出限额不足"
        }
        (400 | 422, _) => "模型端点拒绝参数，请检查模型名称、上下文和输出上限",
        (401 | 403, _) => "模型端点拒绝认证，请检查 API key 和模型权限",
        (404, _) => "模型端点或模型不存在，请检查地址和模型名称",
        (429, _) => "模型端点限流或配额不足，请稍后重试",
        (300..=399, _) => "模型端点要求重定向，请填写最终地址",
        _ => "模型端点返回错误",
    };
    error("HTTP", format!("{detail}（HTTP {status}）"))
}

async fn read_body(mut response: Response, limit: usize) -> Result<Vec<u8>, AttemptError> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| AttemptError::Network)? {
        if chunk.len() > limit - bytes.len() {
            return Err(AttemptError::Fatal(error("HTTP", "模型端点响应体过大")));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

async fn send(request: RequestBuilder, api_key: &str) -> Result<Response, AttemptError> {
    let request = if api_key.is_empty() {
        request
    } else {
        request.bearer_auth(api_key)
    };
    let response = request.send().await.map_err(|_| AttemptError::Network)?;
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    if matches!(status.as_u16(), 408 | 504) {
        return Err(AttemptError::Network);
    }
    // Keep endpoint-supplied text out of diagnostics, even for errors on discovery.
    let bytes = read_body(response, 64 * 1024).await.unwrap_or_default();
    let body = serde_json::from_slice(&bytes).unwrap_or_default();
    Err(AttemptError::Fatal(status_error(status.as_u16(), &body)))
}

struct Model {
    id: String,
    input_limit: usize,
}

async fn model_list(client: &Client, endpoint: &ModelConfig) -> Result<Value, AttemptError> {
    let request = client.get(format!("{}/models", endpoint.base_url));
    let response = send(request, &endpoint.api_key).await?;
    let bytes = read_body(response, 2 * 1024 * 1024).await?;
    serde_json::from_slice(&bytes)
        .map_err(|_| AttemptError::Fatal(error("LLM", "模型端点返回了无效 JSON")))
}

async fn discover_model(client: &Client, endpoint: &ModelConfig) -> Result<Model, AttemptError> {
    let models = model_list(client, endpoint)
        .await
        .map_err(|cause| match cause {
            AttemptError::Fatal(reason) => AttemptError::Fatal(error(
                &reason.source,
                format!("获取模型列表失败，请填写模型名称。{}", reason.message),
            )),
            AttemptError::Network => AttemptError::Network,
        })?;
    if let Some([model]) = models["data"].as_array().map(Vec::as_slice)
        && let Some(id) = model["id"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    {
        let input_limit = ["max_input_tokens", "max_model_len", "context_length"]
            .iter()
            .filter_map(|field| model[*field].as_u64())
            .fold(INPUT_LIMIT as u64, u64::min) as usize;
        return Ok(Model {
            id: id.into(),
            input_limit,
        });
    }
    Err(AttemptError::Fatal(error(
        "LLM",
        "端点未返回唯一可用模型，请在 API-KEY 设置中填写模型名称",
    )))
}

fn system_prompt(key: &ReportKey, language: &str) -> String {
    format!(
        "根据所给素材生成 {kind} 报告，周期起点 {start}，输出语言 {language}。\n\
        标明素材中给定的截止日期，只总结已覆盖日期。把日志、日程、历史报告作为事实素材。\n\
        直接返回可离线阅读的 HTML，使用 details/summary 实现折叠。\n\
        若收到本地校验反馈，请按反馈修正并重新返回完整 HTML。\n\
        产品 TSX 组件中 DewButton 是露珠按钮，DewContainer 用于水平或竖直排列内容，\
        WindowShell 提供控制栏和内容区。仅用原生 HTML 表达这些交互，不输出脚本、TSX 或 Markdown 围栏。",
        kind = key.0,
        start = key.1
    )
}

#[derive(Serialize)]
struct Message {
    role: &'static str,
    content: String,
}

impl Message {
    fn new(role: &'static str, content: String) -> Self {
        Self { role, content }
    }
}

pub(super) fn input_exceeded(tokens: u64, limit: usize) -> StorageError {
    error(
        "LLM",
        format!("输入上下文过长，输入为 {tokens} tokens，超过有效输入上限 {limit} tokens"),
    )
}

impl Model {
    fn last_round(&self, messages: &[Message]) -> Result<bool, StorageError> {
        let tokenizer = bpe_for_model(&self.id).ok();
        let count = |text: &str| tokenizer.map_or(text.len(), |bpe| bpe.count_ordinary(text));
        let frame = if self.id == "gpt-3.5-turbo-0301" {
            4
        } else {
            3
        };
        let tokens = 3 + messages
            .iter()
            .map(|m| frame + count(m.role) + count(&m.content))
            .sum::<usize>();
        if tokens > self.input_limit {
            return Err(input_exceeded(tokens as u64, self.input_limit));
        }
        Ok(100 * tokens > 95 * self.input_limit)
    }
}

fn validate_html(html: &str) -> Result<(), &'static str> {
    let content = html.trim();
    if content.starts_with("```")
        || content.starts_with("~~~")
        || content.lines().next_back().is_some_and(|line| {
            let line = line.trim();
            line.len() >= 3 && (line.bytes().all(|c| c == b'`') || line.bytes().all(|c| c == b'~'))
        })
    {
        return Err("去掉 Markdown 围栏，直接返回 HTML");
    }
    if !content.is_empty() && (!content.starts_with('<') || !content.ends_with('>')) {
        return Err("报告内容不是完整的 HTML");
    }
    let document = dom_query::Document::from(content);
    document.select("title,script,style,noscript,iframe,object,embed,template,textarea,xmp,noembed,noframes,plaintext,svg,math").remove();
    let text = document.select("body").text();
    if text.chars().any(|c| {
        !c.is_whitespace()
            && !c.is_control()
            && !matches!(c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}')
    }) {
        Ok(())
    } else {
        Err("离线阅读器中没有可见正文")
    }
}

pub(super) async fn complete(
    client: &Client,
    endpoint: ModelConfig,
    key: &ReportKey,
    language: &str,
    material: String,
) -> Completion {
    let mut remaining = NETWORK_RETRIES;
    let model = if endpoint.model.is_empty() {
        retry_network(&mut remaining, || discover_model(client, &endpoint)).await?
    } else {
        Model {
            id: endpoint.model,
            input_limit: INPUT_LIMIT,
        }
    };
    let url = format!("{}/chat/completions", endpoint.base_url);
    let mut messages = vec![
        Message::new("system", system_prompt(key, language)),
        Message::new("user", material),
    ];
    loop {
        let last = model.last_round(&messages)?;
        let body = json!({
            "model": model.id, "messages": messages, "max_tokens": OUTPUT_LIMIT, "stream": true
        });
        let html = retry_network(&mut remaining, || async {
            let response = send(client.post(&url).json(&body), &endpoint.api_key).await?;
            stream::receive(response, &model.id, model.input_limit).await
        })
        .await?;
        match validate_html(&html) {
            Ok(()) => return Ok(html),
            Err(reason) if last => return Err(error("LLM", reason)),
            Err(reason) => {
                messages.push(Message::new("assistant", html));
                messages.push(Message::new("user", reason.into()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_requires_html_with_visible_offline_text() {
        assert!(validate_html("<details><summary>成果</summary>完工</details>").is_ok());
        assert!(validate_html("<pre><code>```rust\ncode\n```</code></pre>").is_ok());
        for html in [
            "",
            "<article></article>",
            "<title>Report</title><p> </p>",
            "<style>p { color: red }</style>",
            "<svg><text>image</text></svg>",
            "<p>&nbsp;&#x200B;</p>",
        ] {
            assert_eq!(validate_html(html), Err("离线阅读器中没有可见正文"));
        }
        assert_eq!(validate_html("done"), Err("报告内容不是完整的 HTML"));
        assert_eq!(
            validate_html("```html\n<p>完成</p>\n```"),
            Err("去掉 Markdown 围栏，直接返回 HTML")
        );
    }

    #[test]
    fn input_budget_counts_every_role_frame_and_original_utf8_byte() {
        let model = Model {
            id: "unknown".into(),
            input_limit: 1000,
        };
        let messages = |n: usize| {
            vec![
                Message::new("system", "中".into()),
                Message::new("user", "x".repeat(n - 22)),
            ]
        };
        for (tokens, last) in [(950, false), (951, true), (960, true), (1000, true)] {
            assert_eq!(model.last_round(&messages(tokens)).unwrap(), last);
        }
        let expected = "输入上下文过长，输入为 1010 tokens，超过有效输入上限 1000 tokens";
        assert_eq!(
            model.last_round(&messages(1010)).unwrap_err().message,
            expected
        );
        let mut history = messages(940);
        assert!(!model.last_round(&history).unwrap());
        history.push(Message::new("assistant", "x".repeat(50)));
        history.push(Message::new("user", "x".into()));
        assert_eq!(model.last_round(&history).unwrap_err().message, expected);
    }

    #[test]
    fn known_tokenizer_accepts_material_larger_than_the_byte_estimate() {
        let model = Model {
            id: "gpt-4o".into(),
            input_limit: INPUT_LIMIT,
        };
        let messages = [Message::new("user", "word ".repeat(110_000))];
        assert!(!model.last_round(&messages).unwrap());
    }
}
