mod endpoint;
#[cfg(test)]
mod tests;

use crate::database::error;
use crate::model_settings::ModelConfig;
use crate::models::StorageError;
use reqwest::Client;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tokio::sync::{Semaphore, watch};

type ReportKey = (String, String);
type Completion = Result<String, StorageError>;
type Jobs = HashMap<ReportKey, watch::Receiver<Option<Completion>>>;

pub(crate) struct LlmTransport {
    client: OnceLock<Client>,
    permits: Arc<Semaphore>,
    jobs: Arc<Mutex<Jobs>>,
}

impl LlmTransport {
    pub(crate) fn new() -> Self {
        Self {
            client: OnceLock::new(),
            permits: Arc::new(Semaphore::new(7)),
            jobs: Arc::default(),
        }
    }

    fn client(&self) -> Result<Client, StorageError> {
        if let Some(client) = self.client.get() {
            return Ok(client.clone());
        }
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(180))
            .build()
            .map_err(|_| error("HTTP", "无法初始化模型连接"))?;
        Ok(self.client.get_or_init(|| client).clone())
    }

    pub(crate) async fn generate(
        &self,
        key: ReportKey,
        endpoint: ModelConfig,
        language: String,
        material: String,
    ) -> Completion {
        let client = self.client()?;
        let mut receiver = {
            let mut jobs = self.jobs.lock().expect("model task registry poisoned");
            match jobs.entry(key.clone()) {
                Entry::Occupied(job) => job.get().clone(),
                Entry::Vacant(job) => {
                    let (sender, receiver) = watch::channel(None);
                    job.insert(receiver.clone());
                    let permits = self.permits.clone();
                    let registry = self.jobs.clone();
                    // A window may disappear while its task is queued or running.
                    tokio::spawn(async move {
                        let permit = permits.acquire().await.expect("model queue closed");
                        let result =
                            endpoint::complete(&client, endpoint, &key, &language, material).await;
                        drop(permit);
                        let mut jobs = registry.lock().expect("model task registry poisoned");
                        jobs.remove(&key);
                        sender.send_replace(Some(result));
                    });
                    receiver
                }
            }
        };
        receiver
            .wait_for(Option::is_some)
            .await
            .map_err(|_| error("LLM", "模型任务已中止"))?
            .as_ref()
            .expect("completed task has a result")
            .clone()
    }
}
