use super::endpoint::{AttemptError, OUTPUT_LIMIT, input_exceeded};
use crate::database::error;
use reqwest::Response;
use serde::Deserialize;
use serde_json::{Map, Value};
use tiktoken_rs::bpe_for_model;

fn malformed() -> AttemptError {
    AttemptError::Fatal(error("LLM", "模型端点返回了无效 SSE 事件"))
}

fn output_too_large() -> AttemptError {
    AttemptError::Fatal(error("LLM", "模型输出超过 256K tokens"))
}

#[derive(Deserialize)]
struct Delta {
    content: Option<String>,
}

#[derive(Deserialize)]
struct Choice {
    index: Option<u64>,
    delta: Option<Delta>,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    prompt_tokens: Option<u64>,
    completion_tokens: Option<u64>,
}

#[derive(Deserialize)]
struct Chunk {
    choices: Option<Vec<Choice>>,
    usage: Option<Usage>,
    error: Option<Map<String, Value>>,
}

fn provider_error(details: &Map<String, Value>) -> AttemptError {
    let message = ["code", "type", "status"]
        .iter()
        .filter_map(|key| details.get(*key))
        .find_map(|value| match (value.as_str(), value.as_u64()) {
            (
                Some(
                    "invalid_api_key" | "authentication_error" | "permission_error" | "401" | "403",
                ),
                _,
            )
            | (_, Some(401 | 403)) => Some("模型端点拒绝认证，请检查 API key 和模型权限"),
            (
                Some("rate_limit_exceeded" | "rate_limit_error" | "insufficient_quota" | "429"),
                _,
            )
            | (_, Some(429)) => Some("模型端点限流或配额不足，请稍后重试"),
            _ => None,
        })
        .unwrap_or("模型端点返回错误");
    AttemptError::Fatal(error("LLM", message))
}

#[derive(Default)]
struct Candidate {
    html: String,
    stopped: bool,
    output_count_reported: bool,
}

impl Candidate {
    fn append(&mut self, data: &str, input_limit: usize) -> Result<(), AttemptError> {
        if !data.trim_start().starts_with('{') {
            return Err(malformed());
        }
        let chunk: Chunk = serde_json::from_str(data).map_err(|_| malformed())?;
        if let Some(details) = chunk.error {
            return Err(provider_error(&details));
        }
        match chunk.choices.as_deref() {
            // Providers may send a final usage-only event after finish_reason.
            Some([]) if chunk.usage.is_some() => {}
            Some([choice]) if !self.stopped && choice.index.unwrap_or(0) == 0 => {
                self.append_choice(choice)?;
            }
            _ => return Err(malformed()),
        }
        if let Some(usage) = chunk.usage {
            if let Some(tokens) = usage.prompt_tokens.filter(|&n| n > input_limit as u64) {
                return Err(AttemptError::Fatal(input_exceeded(tokens, input_limit)));
            }
            if let Some(tokens) = usage.completion_tokens {
                if tokens > OUTPUT_LIMIT as u64 {
                    return Err(output_too_large());
                }
                self.output_count_reported = true;
            }
        }
        Ok(())
    }

    fn append_choice(&mut self, choice: &Choice) -> Result<(), AttemptError> {
        match choice.finish_reason.as_deref() {
            Some("stop") => self.stopped = true,
            Some("length") => {
                return Err(AttemptError::Fatal(error(
                    "LLM",
                    "模型输出已截断，请缩短素材或更换模型",
                )));
            }
            Some("content_filter") => {
                return Err(AttemptError::Fatal(error("LLM", "模型端点过滤了输出")));
            }
            None if choice.delta.is_some() => {}
            _ => return Err(malformed()),
        }
        if let Some(content) = choice
            .delta
            .as_ref()
            .and_then(|delta| delta.content.as_ref())
            .filter(|content| !content.is_empty())
        {
            self.output_count_reported = false;
            self.html.push_str(content);
        }
        Ok(())
    }

    fn finish(self, model: &str) -> Result<String, AttemptError> {
        if !self.output_count_reported {
            let tokens =
                bpe_for_model(model).map_or(self.html.len(), |bpe| bpe.count_ordinary(&self.html));
            if tokens > OUTPUT_LIMIT {
                return Err(output_too_large());
            }
        }
        Ok(self.html)
    }
}

#[derive(Default)]
struct Stream {
    line: Vec<u8>,
    data: String,
    seen_line: bool,
    after_cr: bool,
    candidate: Candidate,
}

impl Stream {
    // Decode only complete lines, preserving UTF-8 and CRLF across response chunks.
    fn feed(&mut self, bytes: &[u8], input_limit: usize) -> Result<bool, AttemptError> {
        for segment in bytes.split_inclusive(|b| matches!(b, b'\n' | b'\r')) {
            if std::mem::take(&mut self.after_cr) && segment == b"\n" {
                continue;
            }
            let (end, rest) = segment.split_last().expect("nonempty segment");
            if !matches!(end, b'\n' | b'\r') {
                self.line.extend_from_slice(segment);
                continue;
            }
            self.after_cr = *end == b'\r';
            self.line.extend_from_slice(rest);
            if self.end_line(input_limit)? {
                return Ok(true);
            }
            self.line.clear();
        }
        Ok(false)
    }

    fn end_line(&mut self, input_limit: usize) -> Result<bool, AttemptError> {
        let line = std::str::from_utf8(&self.line).map_err(|_| malformed())?;
        let line = if std::mem::replace(&mut self.seen_line, true) {
            line
        } else {
            line.trim_start_matches('\u{feff}')
        };
        if line.is_empty() {
            if let Some(data) = self.data.strip_suffix('\n') {
                if data.trim() == "[DONE]" {
                    return Ok(true);
                }
                self.candidate.append(data, input_limit)?;
                self.data.clear();
            }
        } else {
            let (field, value) = line.split_once(':').unwrap_or((line, ""));
            if field == "data" {
                self.data.push_str(value.strip_prefix(' ').unwrap_or(value));
                self.data.push('\n');
            }
        }
        Ok(false)
    }
}

pub(super) async fn receive(
    mut response: Response,
    model: &str,
    input_limit: usize,
) -> Result<String, AttemptError> {
    if let Some(kind) = response.headers().get(reqwest::header::CONTENT_TYPE)
        && !kind
            .to_str()
            .unwrap_or("")
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .eq_ignore_ascii_case("text/event-stream")
    {
        return Err(malformed());
    }
    let mut stream = Stream::default();
    let mut bytes = 0usize;
    while let Some(chunk) = response.chunk().await.map_err(|_| AttemptError::Network)? {
        bytes += chunk.len();
        if bytes > 64 * 1024 * 1024 {
            return Err(AttemptError::Fatal(error("HTTP", "模型端点响应体过大")));
        }
        if stream.feed(&chunk, input_limit)? {
            return stream.candidate.finish(model);
        }
    }
    Err(AttemptError::Network)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_can_be_a_network_chunk() {
        let wire = concat!(
            "\u{feff}: keepalive\r\n",
            "event: message\r\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"<ar\"}}]}\r\n\r\n",
            "data: {\"choices\":[\r",
            "data: {\"delta\":{\"content\":\"ticle>日报</article>\"},\"finish_reason\":\"stop\"}]}\r\r",
            "data: {\"choices\":[],\"usage\":{\"completion_tokens\":12}}\n\n",
            "data: [DONE]\r\r"
        );
        let mut stream = Stream::default();
        for (i, byte) in wire.as_bytes().iter().enumerate() {
            assert_eq!(stream.feed(&[*byte], 1024).unwrap(), i + 1 == wire.len());
        }
        assert_eq!(
            stream.candidate.finish("unknown").unwrap(),
            "<article>日报</article>"
        );
    }

    #[test]
    fn malformed_events_and_invalid_usage_return_specific_safe_errors() {
        for (wire, reason) in [
            (b"data: private invalid json\n\n".as_slice(), "无效 SSE"),
            (b"data: [[{\"delta\":{\"content\":\"x\"}}]]\n\n", "无效 SSE"),
            (b"data: \xff\n\n", "无效 SSE"),
            (
                b"data: {\"choices\":[{\"delta\":{\"content\":7}}]}\n\n",
                "无效 SSE",
            ),
            (
                b"data: {\"choices\":[{\"index\":1,\"delta\":{\"content\":\"x\"}}]}\n\n",
                "无效 SSE",
            ),
            (
                b"data: {\"choices\":[{\"finish_reason\":\"length\"}]}\n\n",
                "截断",
            ),
            (
                b"data: {\"choices\":[],\"usage\":{\"completion_tokens\":262145}}\n\n",
                "256K",
            ),
            (
                b"data: {\"choices\":[],\"usage\":{\"prompt_tokens\":11}}\n\n",
                "11 tokens",
            ),
        ] {
            let Err(AttemptError::Fatal(e)) = Stream::default().feed(wire, 10) else {
                panic!("expected terminal stream error");
            };
            assert!(e.message.contains(reason));
            assert!(!e.message.contains("private"));
        }
        let mut stream = Stream::default();
        assert!(
            !stream
                .feed(
                    b"data: {\"choices\":[{\"finish_reason\":\"stop\"}]}\n\ndata: [DON",
                    10
                )
                .unwrap()
        );
    }

    #[test]
    fn output_after_intermediate_usage_requires_a_fresh_count() {
        let mut stream = Stream::default();
        let hello = b"data: {\"choices\":[{\"delta\":{\"role\":\"assistant\"}}],\"usage\":{\"completion_tokens\":0}}\n\n";
        assert!(!stream.feed(hello, 1000).unwrap());
        let content = "x".repeat(OUTPUT_LIMIT + 1);
        let chunk = serde_json::json!({"choices":[{"delta":{"content": content}}]});
        let wire = format!("data: {chunk}\n\ndata: [DONE]\n\n");
        assert!(stream.feed(wire.as_bytes(), 1000).unwrap());
        let Err(AttemptError::Fatal(e)) = stream.candidate.finish("unknown") else {
            panic!("intermediate usage did not cover the later content");
        };
        assert!(e.message.contains("256K"));
    }

    #[test]
    fn typed_provider_errors_keep_only_the_diagnostic_category() {
        for (tag, value, reason) in [
            ("code", serde_json::json!("invalid_api_key"), "拒绝认证"),
            ("type", serde_json::json!("rate_limit_error"), "限流"),
            ("code", serde_json::json!(429), "限流"),
            ("type", serde_json::json!("server_error"), "端点返回错误"),
        ] {
            let chunk = serde_json::json!({"error":{tag:value, "message":"private details"}});
            let wire = format!("event: error\ndata: {chunk}\n\n");
            let Err(AttemptError::Fatal(e)) = Stream::default().feed(wire.as_bytes(), 1000) else {
                panic!("expected provider error");
            };
            assert!(e.message.contains(reason));
            assert!(!e.message.contains("private") && !e.message.contains("HTTP"));
        }
    }
}
