mod endpoint;
mod stream;
#[cfg(test)]
mod tests;

use crate::database::error;
use crate::model_settings::ModelConfig;
use crate::models::StorageError;
use crate::report_jobs::{Jobs, Period as ReportKey};
use reqwest::Client;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::Semaphore;

type Completion = Result<String, StorageError>;

pub(crate) struct LlmTransport {
    client: OnceLock<Client>,
    permits: Arc<Semaphore>,
    jobs: Jobs<String>,
}

impl LlmTransport {
    pub(crate) fn new() -> Self {
        Self {
            client: OnceLock::new(),
            permits: Arc::new(Semaphore::new(7)),
            jobs: Jobs::default(),
        }
    }

    fn client(&self) -> Result<Client, StorageError> {
        if let Some(client) = self.client.get() {
            return Ok(client.clone());
        }
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .timeout(Duration::from_secs(180))
            .build()
            .map_err(|_| error("HTTP", "无法初始化模型连接"))?;
        Ok(self.client.get_or_init(|| client).clone())
    }

    pub(crate) fn completion(
        &self,
        key: ReportKey,
        endpoint: ModelConfig,
        language: String,
        material: String,
    ) -> impl Future<Output = Completion> + Send + 'static + use<> {
        let client = self.client();
        let permits = self.permits.clone();
        async move {
            let client = client?;
            let _permit = permits.acquire().await.expect("model queue closed");
            endpoint::complete(&client, endpoint, &key, &language, material).await
        }
    }

    pub(crate) async fn generate(
        &self,
        key: ReportKey,
        endpoint: ModelConfig,
        language: String,
        material: String,
    ) -> Completion {
        let work = self.completion(key.clone(), endpoint, language, material);
        self.jobs.run(key, work, || {}).await
    }
}
