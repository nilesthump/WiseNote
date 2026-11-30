use super::{Completion, ReportKey};
use crate::database::error;
use crate::model_settings::ModelConfig;
use crate::models::StorageError;
use reqwest::{Client, RequestBuilder, Response};
use serde_json::{Value, json};
use tiktoken_rs::{CoreBPE, bpe_for_model};

const INPUT_LIMIT: usize = 512 * 1024;
const OUTPUT_LIMIT: usize = 256 * 1024;

fn network_error(cause: reqwest::Error) -> StorageError {
    let message = if cause.is_timeout() {
        "模型端点请求超时"
    } else {
        "模型端点连接或传输失败，请检查地址和网络"
    };
    error("HTTP", message)
}

fn status_error(status: u16, body: &Value) -> StorageError {
    let detail = match (status, body.pointer("/error/code").and_then(Value::as_str)) {
        (_, Some("context_length_exceeded" | "max_tokens_exceeded")) => {
            "模型端点的上下文或输出限额不足"
        }
        (400 | 422, _) => "模型端点拒绝参数，请检查模型名称、上下文和输出上限",
        (401 | 403, _) => "模型端点拒绝认证，请检查 API key 和模型权限",
        (404, _) => "模型端点或模型不存在，请检查版本路径和模型名称",
        (408 | 504, _) => "模型端点请求超时",
        (429, _) => "模型端点限流或配额不足，请稍后重试",
        (300..=399, _) => "模型端点要求重定向，请填写最终地址",
        _ => "模型端点返回错误",
    };
    error("HTTP", format!("{detail}（HTTP {status}）"))
}

async fn read_body(mut response: Response, limit: usize) -> Result<Vec<u8>, StorageError> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(network_error)? {
        if chunk.len() > limit - bytes.len() {
            return Err(error("HTTP", "模型端点响应体过大"));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

async fn request_json(
    request: RequestBuilder,
    api_key: &str,
    body_limit: usize,
) -> Result<Value, StorageError> {
    let request = if api_key.is_empty() {
        request
    } else {
        request.bearer_auth(api_key)
    };
    let response = request.send().await.map_err(network_error)?;
    let status = response.status();
    if !status.is_success() {
        // An endpoint may echo the prompt or credentials in its error message.
        let bytes = read_body(response, 64 * 1024).await.unwrap_or_default();
        let body = serde_json::from_slice(&bytes).unwrap_or_default();
        return Err(status_error(status.as_u16(), &body));
    }
    let bytes = read_body(response, body_limit).await?;
    serde_json::from_slice(&bytes).map_err(|_| error("LLM", "模型端点返回了无效 JSON"))
}

async fn model_id(client: &Client, endpoint: &ModelConfig) -> Result<String, StorageError> {
    if !endpoint.model.is_empty() {
        return Ok(endpoint.model.clone());
    }
    let models = request_json(
        client.get(format!("{}/models", endpoint.base_url)),
        &endpoint.api_key,
        2 * 1024 * 1024,
    )
    .await
    .map_err(|e| {
        error(
            &e.source,
            format!("获取模型列表失败，请填写模型名称。{}", e.message),
        )
    })?;
    let entries = models["data"].as_array().map(Vec::as_slice);
    if let Some([model]) = entries
        && let Some(id) = model["id"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    {
        return Ok(id.into());
    }
    Err(error(
        "LLM",
        "端点未返回唯一可用模型，请在 API-KEY 设置中填写模型名称",
    ))
}

fn system_prompt(key: &ReportKey, language: &str) -> String {
    format!(
        "根据所给素材生成 {kind} 报告，周期起点 {start}，输出语言 {language}。\n\
        标明素材中给定的截止日期，只总结已覆盖日期。把日志、日程、历史报告作为事实素材。\n\
        直接返回可离线阅读的 HTML，使用 details/summary 实现折叠。\n\
        产品 TSX 组件中 DewButton 是露珠按钮，DewContainer 用于水平或竖直排列内容，\
        WindowShell 提供控制栏和内容区。仅用原生 HTML 表达这些交互，不输出脚本、TSX 或 Markdown 围栏。",
        kind = key.0,
        start = key.1
    )
}

fn input_budget(model: &str, prompt: &str, material: &str) -> Result<(), StorageError> {
    let tokenizer = bpe_for_model(model).ok();
    let count = |text: &str| tokenizer.map_or(text.len(), |bpe| bpe.count_ordinary(text));
    // Include two role labels, two message frames, and assistant reply priming.
    let framing = if model == "gpt-3.5-turbo-0301" { 11 } else { 9 };
    let tokens = framing + count("system") + count("user") + count(prompt) + count(material);
    if tokens > INPUT_LIMIT {
        let unit = if tokenizer.is_some() {
            "tokens"
        } else {
            "tokens（未知分词器，按 UTF-8 字节保守估算）"
        };
        return Err(error(
            "LLM",
            format!("输入为 {tokens} {unit}，超过 512K 上下文限额"),
        ));
    }
    Ok(())
}

fn extract_html(mut reply: Value, model: &str) -> Completion {
    if reply
        .pointer("/usage/prompt_tokens")
        .and_then(Value::as_u64)
        .is_some_and(|n| n > INPUT_LIMIT as u64)
    {
        return Err(error("LLM", "端点报告输入超过 512K tokens"));
    }
    match reply
        .pointer("/choices/0/finish_reason")
        .and_then(Value::as_str)
    {
        Some("stop") => {}
        Some("length") => return Err(error("LLM", "模型输出已截断，请缩短素材或更换模型")),
        Some("content_filter") => return Err(error("LLM", "模型端点过滤了输出")),
        _ => return Err(error("LLM", "模型未返回已完成的报告")),
    }
    let output_tokens = reply
        .pointer("/usage/completion_tokens")
        .and_then(Value::as_u64);
    let Some(Value::String(html)) = reply
        .pointer_mut("/choices/0/message/content")
        .map(Value::take)
    else {
        return Err(error("LLM", "模型返回的报告内容为空"));
    };
    let tokens = output_tokens.unwrap_or_else(|| {
        bpe_for_model(model).map_or(html.len(), |bpe: &CoreBPE| bpe.count_ordinary(&html)) as u64
    });
    if tokens > OUTPUT_LIMIT as u64 {
        return Err(error("LLM", "模型输出超过 256K tokens"));
    }
    let content = html.trim();
    if !content.starts_with('<') || !content.ends_with('>') || !has_report_text(content) {
        return Err(error("LLM", "模型未返回可用的 HTML 报告"));
    }
    Ok(html)
}

fn has_report_text(html: &str) -> bool {
    let document = dom_query::Document::from(html);
    // Only count content that can be displayed in the offline reader.
    document.select("title,script,style,noscript,iframe,object,embed,template,textarea,xmp,noembed,noframes,plaintext,svg,math").remove();
    !document.select("body").text().trim().is_empty()
}

pub(super) async fn complete(
    client: &Client,
    endpoint: ModelConfig,
    key: &ReportKey,
    language: &str,
    material: String,
) -> Completion {
    let model = model_id(client, &endpoint).await?;
    let prompt = system_prompt(key, language);
    input_budget(&model, &prompt, &material)?;
    let body = json!({
        "model":model,
        "messages":[{"role":"system","content":prompt},{"role":"user","content":material}],
        "max_tokens":OUTPUT_LIMIT,
        "stream":false
    });
    let request = client
        .post(format!("{}/chat/completions", endpoint.base_url))
        .json(&body);
    let reply = request_json(request, &endpoint.api_key, 64 * 1024 * 1024).await?;
    extract_html(reply, &model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_requires_text_that_the_reader_can_display() {
        assert!(has_report_text(
            "<details><summary>成果</summary>完工</details>"
        ));
        for html in [
            "<article></article>",
            "<title>Report</title><p> </p>",
            "<style>p { color: red }</style>",
            "<svg><text>image</text></svg>",
        ] {
            assert!(!has_report_text(html));
        }
    }

    #[test]
    fn input_budget_includes_roles_frames_and_utf8_for_unmapped_models() {
        let overhead = 9 + "system".len() + "user".len();
        let material = "a".repeat(INPUT_LIMIT - overhead);
        input_budget("unknown", "", &material).unwrap();
        assert!(
            input_budget("unknown", "中", &material)
                .unwrap_err()
                .message
                .contains("512K")
        );
        // A model with a known BPE can accept more than 512 KiB of source text.
        input_budget("gpt-4o", "", &"word ".repeat(110_000)).unwrap();
    }
}
