use super::*;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;
use tokio::time::timeout;

struct Fixture {
    listener: TcpListener,
    transport: Arc<LlmTransport>,
}

struct Call {
    socket: TcpStream,
    headers: String,
    body: Value,
}

impl Fixture {
    async fn new() -> Self {
        let transport = LlmTransport::new();
        let client = Client::builder().no_proxy().build().unwrap();
        transport.client.set(client).unwrap();
        Self {
            listener: TcpListener::bind("127.0.0.1:0").await.unwrap(),
            transport: Arc::new(transport),
        }
    }

    fn generate(&self, day: u8, model: &str) -> JoinHandle<Completion> {
        let endpoint = ModelConfig {
            base_url: format!("http://{}/custom/v1", self.listener.local_addr().unwrap()),
            model: model.into(),
            api_key: "fixture-key".into(),
        };
        let transport = self.transport.clone();
        tokio::spawn(async move {
            transport
                .generate(
                    ("day".into(), format!("2026-12-{day:02}")),
                    endpoint,
                    "en".into(),
                    "fixture material".into(),
                )
                .await
        })
    }

    async fn receive(&self) -> Call {
        let (stream, _) = self.listener.accept().await.unwrap();
        let mut socket = BufReader::new(stream);
        let mut headers = String::new();
        let mut size = 0;
        loop {
            let mut line = String::new();
            assert_ne!(socket.read_line(&mut line).await.unwrap(), 0);
            if line == "\r\n" {
                break;
            }
            if let Some(len) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                size = len.trim().parse().unwrap();
            }
            headers.push_str(&line);
        }
        let mut bytes = vec![0; size];
        socket.read_exact(&mut bytes).await.unwrap();
        Call {
            socket: socket.into_inner(),
            headers,
            body: if size == 0 {
                Value::Null
            } else {
                serde_json::from_slice(&bytes).unwrap()
            },
        }
    }
}

impl Call {
    async fn respond(mut self, status: u16, body: &Value) {
        let body = body.to_string();
        let reply = format!(
            "HTTP/1.1 {status} Fixture\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        self.socket.write_all(reply.as_bytes()).await.unwrap();
    }
}

fn success() -> Value {
    json!({"choices":[{"message":{"content":"<article>完成</article>"},"finish_reason":"stop"}]})
}

fn run(scenario: impl Future<Output = ()>) {
    tauri::async_runtime::block_on(async {
        timeout(Duration::from_secs(20), scenario).await.unwrap()
    });
}

#[test]
fn discovers_single_model_and_posts_only_the_selected_material() {
    run(async {
        let fixture = Fixture::new().await;
        let task = fixture.generate(1, "");
        let models = fixture.receive().await;
        assert!(models.headers.starts_with("GET /custom/v1/models "));
        models
            .respond(200, &json!({"data":[{"id":"only-model"}]}))
            .await;
        let completion = fixture.receive().await;
        assert!(
            completion
                .headers
                .starts_with("POST /custom/v1/chat/completions ")
        );
        assert!(
            completion
                .headers
                .to_ascii_lowercase()
                .contains("authorization: bearer fixture-key")
        );
        assert_eq!(completion.body["model"], "only-model");
        assert_eq!(completion.body["max_tokens"], 256 * 1024);
        let messages = completion.body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 2);
        let prompt = messages[0]["content"].as_str().unwrap();
        for required in ["en", "2026-12-01", "DewButton", "WindowShell", "HTML"] {
            assert!(prompt.contains(required));
        }
        assert_eq!(messages[1]["content"], "fixture material");
        completion.respond(200, &success()).await;
        assert_eq!(task.await.unwrap().unwrap(), "<article>完成</article>");
        for data in [json!([]), json!([{"id":"one"},{"id":"two"}])] {
            let task = fixture.generate(1, "");
            fixture
                .receive()
                .await
                .respond(200, &json!({"data":data}))
                .await;
            assert!(
                task.await
                    .unwrap()
                    .unwrap_err()
                    .message
                    .contains("填写模型名称")
            );
        }
    });
}

#[test]
fn seven_active_jobs_share_duplicate_failures_survive_departure_and_allow_retry() {
    run(async {
        let fixture = Fixture::new().await;
        let mut tasks = vec![];
        let mut held = vec![];
        for day in 1..=7 {
            tasks.push(fixture.generate(day, "configured"));
            let call = fixture.receive().await;
            assert!(call.headers.starts_with("POST "));
            held.push(call);
        }
        let mut duplicate = fixture.generate(1, "configured");
        let eighth = fixture.generate(8, "configured");
        assert!(
            timeout(Duration::from_millis(100), &mut duplicate)
                .await
                .is_err()
        );
        assert!(
            timeout(Duration::from_millis(100), fixture.listener.accept())
                .await
                .is_err()
        );
        assert_eq!(fixture.transport.permits.available_permits(), 0);
        // Dropping the originating window must leave the existing request running.
        tasks.remove(0).abort();
        held.remove(0)
            .respond(
                429,
                &json!({"error":{"message":"fixture material / fixture-key"}}),
            )
            .await;
        let failure = duplicate.await.unwrap().unwrap_err().message;
        assert!(failure.contains("429"));
        assert!(!failure.contains("fixture"));
        fixture.receive().await.respond(200, &success()).await;
        eighth.await.unwrap().unwrap();
        for call in held {
            call.respond(200, &success()).await;
        }
        for task in tasks {
            task.await.unwrap().unwrap();
        }
        let retry = fixture.generate(1, "configured");
        fixture.receive().await.respond(200, &success()).await;
        retry.await.unwrap().unwrap();
        assert!(fixture.transport.jobs.lock().unwrap().is_empty());
    });
}

#[test]
fn endpoint_context_rejection_truncation_and_unusable_html_are_recoverable() {
    run(async {
        let fixture = Fixture::new().await;
        for (status, reply, reason) in [
            (
                400,
                json!({"error":{"code":"context_length_exceeded"}}),
                "上下文",
            ),
            (200, json!({"choices":[{"finish_reason":"length"}]}), "截断"),
            (
                200,
                json!({"choices":[{"finish_reason":"stop","message":{"content":"done"}}]}),
                "HTML",
            ),
            (
                200,
                json!({"choices":[{"finish_reason":"stop","message":{"content":"<p>ok</p>"}}],"usage":{"completion_tokens":262145}}),
                "256K",
            ),
        ] {
            let task = fixture.generate(2, "configured");
            fixture.receive().await.respond(status, &reply).await;
            assert!(task.await.unwrap().unwrap_err().message.contains(reason));
        }
    });
}
