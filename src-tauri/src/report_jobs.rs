use crate::database::error;
use crate::models::StorageError;
use std::collections::{HashMap, hash_map::Entry};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

pub(crate) type Period = (String, String);
type ResultReceiver<T> = watch::Receiver<Option<Result<T, StorageError>>>;

#[derive(Default)]
pub(crate) struct Jobs<T> {
    pending: Arc<Mutex<HashMap<Period, ResultReceiver<T>>>>,
}

impl<T: Clone + Send + Sync + 'static> Jobs<T> {
    pub(crate) fn running(&self, key: &Period) -> bool {
        self.pending
            .lock()
            .expect("report registry poisoned")
            .contains_key(key)
    }

    pub(crate) async fn run(
        &self,
        key: Period,
        work: impl Future<Output = Result<T, StorageError>> + Send + 'static,
        notify: impl Fn() + Send + 'static,
    ) -> Result<T, StorageError> {
        let mut receiver = {
            let mut jobs = self.pending.lock().expect("report registry poisoned");
            match jobs.entry(key.clone()) {
                Entry::Occupied(job) => job.get().clone(),
                Entry::Vacant(job) => {
                    let (sender, receiver) = watch::channel(None);
                    job.insert(receiver.clone());
                    let registry = self.pending.clone();
                    // A report continues through its database commit even if every window leaves.
                    tokio::spawn(async move {
                        notify();
                        let result = work.await;
                        registry
                            .lock()
                            .expect("report registry poisoned")
                            .remove(&key);
                        notify();
                        sender.send_replace(Some(result));
                    });
                    receiver
                }
            }
        };
        receiver
            .wait_for(Option::is_some)
            .await
            .map_err(|_| error("报告", "报告任务已中止"))?
            .as_ref()
            .expect("finished task has a result")
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::oneshot;

    #[test]
    fn duplicate_waits_for_the_original_commit_after_its_window_leaves() {
        tauri::async_runtime::block_on(async {
            let registry = Arc::new(Jobs::<i64>::default());
            let key = ("week".into(), "2026-11-29".into());
            let (started, waiting) = oneshot::channel();
            let (commit, until_commit) = oneshot::channel();
            let owner_registry = registry.clone();
            let owner_key = key.clone();
            let owner = tokio::spawn(async move {
                owner_registry
                    .run(
                        owner_key,
                        async move {
                            started.send(()).unwrap();
                            until_commit.await.unwrap();
                            Ok(2)
                        },
                        || {},
                    )
                    .await
            });
            waiting.await.unwrap();
            owner.abort();
            let mut duplicate = std::pin::pin!(registry.run(
                key.clone(),
                async { panic!("duplicate would have written twice") },
                || {}
            ));
            assert!(registry.running(&key));
            assert!(
                tokio::time::timeout(std::time::Duration::from_millis(20), &mut duplicate)
                    .await
                    .is_err()
            );
            commit.send(()).unwrap();
            assert_eq!(duplicate.await.unwrap(), 2);
            assert!(!registry.running(&key));
        });
    }
}
