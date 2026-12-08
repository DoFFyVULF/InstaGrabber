use std::collections::HashMap;
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use serde::Serialize;
use tokio_util::sync::CancellationToken;

use crate::error::CommandError;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveDownload {
    pub job_id: String,
    pub total_items: usize,
    pub started_at: DateTime<Utc>,
}

struct JobEntry {
    token: CancellationToken,
    started_at: DateTime<Utc>,
    total_items: usize,
}

#[derive(Default)]
pub struct JobRegistry {
    inner: Mutex<HashMap<String, JobEntry>>,
}

impl JobRegistry {
    pub fn start(
        &self,
        job_id: &str,
        total_items: usize,
    ) -> Result<CancellationToken, CommandError> {
        if job_id.trim().is_empty() {
            return Err(CommandError::invalid("job id cannot be empty"));
        }

        let mut jobs = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if jobs.contains_key(job_id) {
            return Err(CommandError::new(
                "job_already_running",
                format!("download job {job_id} is already running"),
            ));
        }

        let token = CancellationToken::new();
        jobs.insert(
            job_id.to_string(),
            JobEntry {
                token: token.clone(),
                started_at: Utc::now(),
                total_items,
            },
        );
        Ok(token)
    }

    pub fn cancel(&self, job_id: &str) -> bool {
        let jobs = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(job) = jobs.get(job_id) {
            job.token.cancel();
            true
        } else {
            false
        }
    }

    pub fn cancel_all(&self) {
        let jobs = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for job in jobs.values() {
            job.token.cancel();
        }
    }

    pub fn finish(&self, job_id: &str) {
        let mut jobs = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        jobs.remove(job_id);
    }

    pub fn active(&self) -> Vec<ActiveDownload> {
        let jobs = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut active: Vec<ActiveDownload> = jobs
            .iter()
            .map(|(job_id, job)| ActiveDownload {
                job_id: job_id.clone(),
                total_items: job.total_items,
                started_at: job.started_at,
            })
            .collect();
        active.sort_by_key(|job| job.started_at);
        active
    }
}
