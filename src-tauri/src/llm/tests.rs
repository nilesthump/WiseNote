use super::*;
use crate::test_endpoint::TestEndpoint;
use serde_json::{Value, json};
use tokio::task::JoinHandle;
use tokio::time::timeout;

struct Fixture {
    endpoint: TestEndpoint,
    transport: Arc<LlmTransport>,
}

impl Fixture {
    async fn new() -> Self {
        let transport = LlmTransport::new();
        let client = Client::builder().no_proxy().build().unwrap();
        transport.client.set(client).unwrap();
        Self {
            endpoint: TestEndpoint::new().await,
            transport: Arc::new(transport),
        }
    }

    fn generate(&self, day: u8, model: &str) -> JoinHandle<Completion> {
        self.with_material(day, model, "fixture material".into())
    }

    fn with_material(&self, day: u8, model: &str, material: String) -> JoinHandle<Completion> {
        let endpoint = ModelConfig {
            base_url: self.endpoint.url("/custom/v1"),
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
                    material,
                )
                .await
        })
    }
}

async fn discover_with_limit(endpoint: &TestEndpoint, limit: usize) {
    let call = endpoint.receive().await;
    assert!(call.headers.starts_with("GET "));
    call.respond(
        200,
        &json!({"data":[{"id":"configured","max_input_tokens":limit}]}),
    )
    .await;
}

fn input_count(body: &Value) -> usize {
    body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .fold(3, |count, message| {
            count
                + 3
                + message["role"].as_str().unwrap().len()
                + message["content"].as_str().unwrap().len()
        })
}

#[test]
fn complete_message_budget_controls_sends_and_the_final_round() {
    run(async {
        const LIMIT: usize = 10_000;
        let fixture = Fixture::new().await;
        let task = fixture.with_material(1, "configured", String::new());
        let first = fixture.endpoint.receive().await;
        let framing = input_count(&first.body);
        first.report(SUCCESS).await;
        task.await.unwrap().unwrap();

        let at_count = |count| fixture.with_material(1, "", "a".repeat(count - framing));
        let task = at_count(9500);
        discover_with_limit(&fixture.endpoint, LIMIT).await;
        let first = fixture.endpoint.receive().await;
        assert_eq!(input_count(&first.body), 9500);
        first.report("x").await;
        let correction = fixture.endpoint.receive().await;
        let feedback_cost = input_count(&correction.body) - 9500 - 1;
        assert_eq!(correction.body["messages"][2]["content"], "x");
        correction.report(SUCCESS).await;
        assert_eq!(task.await.unwrap().unwrap(), SUCCESS);

        for final_count in [9600, 10_000] {
            let task = at_count(final_count);
            discover_with_limit(&fixture.endpoint, LIMIT).await;
            let post = fixture.endpoint.receive().await;
            let expected = post.body.clone();
            assert_eq!(input_count(&expected), final_count);
            // Even at 100%, a disconnected final round can resend its exact messages.
            post.stream().await.content("<p>partial").await;
            let retry = fixture.endpoint.receive().await;
            assert_eq!(retry.body, expected);
            retry.report("<article></article>").await;
            assert!(task.await.unwrap().unwrap_err().message.contains("正文"));
        }

        for initial in [9400, 10_100] {
            let task = at_count(initial);
            discover_with_limit(&fixture.endpoint, LIMIT).await;
            if initial == 9400 {
                let post = fixture.endpoint.receive().await;
                assert_eq!(input_count(&post.body), initial);
                post.report(&"x".repeat(10_100 - initial - feedback_cost))
                    .await;
            }
            let message = task.await.unwrap().unwrap_err().message;
            assert!(
                message.contains("10100") && message.contains("10000"),
                "{message}"
            );
        }
    });
}

#[test]
fn interruption_budget_is_shared_across_corrections_and_partial_text_is_discarded() {
    run(async {
        let fixture = Fixture::new().await;
        for exhausted in [false, true] {
            let task = fixture.generate(1, "configured");
            let first = fixture.endpoint.receive().await;
            let expected = first.body.clone();
            first.stream().await.content("<p>lost").await;
            let retry = fixture.endpoint.receive().await;
            assert_eq!(retry.body, expected);
            retry.report("invalid candidate").await;
            let correction = fixture.endpoint.receive().await;
            let expected = correction.body.clone();
            assert_eq!(expected["messages"][2]["content"], "invalid candidate");
            correction.stream().await.content("<p>also lost").await;
            let retry = fixture.endpoint.receive().await;
            assert_eq!(retry.body, expected);
            retry.stream().await.content("prefix").await;
            let last = fixture.endpoint.receive().await;
            assert_eq!(last.body, expected);
            if exhausted {
                last.stream().await.content("lost again").await;
                assert_eq!(
                    task.await.unwrap().unwrap_err().message,
                    "网络异常，已自动重试 3 次"
                );
            } else {
                last.report(SUCCESS).await;
                assert_eq!(task.await.unwrap().unwrap(), SUCCESS);
            }
        }
        let task = fixture.generate(1, "configured");
        for _ in 0..3 {
            fixture
                .endpoint
                .receive()
                .await
                .stream()
                .await
                .content("lost")
                .await;
        }
        fixture.endpoint.receive().await.report(SUCCESS).await;
        assert_eq!(task.await.unwrap().unwrap(), SUCCESS);
    });
}

const SUCCESS: &str = "<article>完成</article>";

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
        let models = fixture.endpoint.receive().await;
        assert!(models.headers.starts_with("GET /custom/v1/models "));
        models
            .respond(200, &json!({"data":[{"id":"only-model"}]}))
            .await;
        let completion = fixture.endpoint.receive().await;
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
        completion.report(SUCCESS).await;
        assert_eq!(task.await.unwrap().unwrap(), "<article>完成</article>");
        for data in [json!([]), json!([{"id":"one"},{"id":"two"}])] {
            let task = fixture.generate(1, "");
            fixture
                .endpoint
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
            let call = fixture.endpoint.receive().await;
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
            timeout(Duration::from_millis(100), fixture.endpoint.receive())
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
        fixture.endpoint.receive().await.report(SUCCESS).await;
        eighth.await.unwrap().unwrap();
        for call in held {
            call.report(SUCCESS).await;
        }
        for task in tasks {
            task.await.unwrap().unwrap();
        }
        let retry = fixture.generate(1, "configured");
        fixture.endpoint.receive().await.report(SUCCESS).await;
        retry.await.unwrap().unwrap();
        assert!(
            !fixture
                .transport
                .jobs
                .running(&("day".into(), "2026-12-01".into()))
        );
    });
}

#[test]
fn endpoint_rejections_return_specific_diagnostics() {
    run(async {
        let fixture = Fixture::new().await;
        for (status, reply, reason) in [
            (401, json!({}), "拒绝认证"),
            (404, json!({}), "模型不存在"),
            (
                400,
                json!({"error":{"code":"context_length_exceeded"}}),
                "上下文",
            ),
        ] {
            let task = fixture.generate(2, "configured");
            let call = fixture.endpoint.receive().await;
            assert!(
                call.headers
                    .starts_with("POST /custom/v1/chat/completions ")
            );
            call.respond(status, &reply).await;
            let failure = task.await.unwrap().unwrap_err();
            assert!(failure.message.contains(reason));
            assert!(failure.message.contains(&format!("HTTP {status}")));
        }
    });
}
