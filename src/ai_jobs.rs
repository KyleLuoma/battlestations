use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

use anyhow::Result;
use serde::Serialize;

use crate::ai::{Draft, ModelConfig, generate_from_text, load_model_config};

static NEXT_JOB_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AiJobStatus {
    Queued,
    Generating,
    ReviewRequired,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug, Serialize)]
pub struct AiJobView {
    pub id: String,
    pub status: AiJobStatus,
    pub error: Option<String>,
    pub draft: Option<AiDraft>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AiDraft {
    pub yaml: String,
    pub song: crate::domain::Song,
}

#[derive(Default)]
struct AiJob {
    status: AiJobStatus,
    error: Option<String>,
    draft: Option<AiDraft>,
    cancelled: bool,
}

impl Default for AiJobStatus {
    fn default() -> Self {
        Self::Queued
    }
}

#[derive(Clone)]
pub struct AiJobManager {
    config_path: Arc<PathBuf>,
    jobs: Arc<Mutex<HashMap<String, AiJob>>>,
}

impl AiJobManager {
    pub fn new(config_path: PathBuf) -> Self {
        Self {
            config_path: Arc::new(config_path),
            jobs: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn start(&self, source: String, context: String) -> Result<String> {
        if source.trim().is_empty() {
            anyhow::bail!("song source must not be empty");
        }
        if context.trim().is_empty() {
            anyhow::bail!("performance context must not be empty");
        }
        if source.len() > 512 * 1024 {
            anyhow::bail!("song source is too large");
        }
        let config = load_model_config(&self.config_path)?;
        let id = format!("ai-{}", NEXT_JOB_ID.fetch_add(1, Ordering::Relaxed));
        self.jobs
            .lock()
            .expect("AI jobs mutex poisoned")
            .insert(id.clone(), AiJob::default());
        let jobs = self.jobs.clone();
        let worker_id = id.clone();
        std::thread::spawn(move || {
            update_job(&jobs, &worker_id, |job| {
                job.status = AiJobStatus::Generating;
            });
            if is_cancelled(&jobs, &worker_id) {
                return;
            }
            let result = draft_from(config, &source, &context);
            update_job(&jobs, &worker_id, |job| {
                if job.cancelled {
                    return;
                }
                match result {
                    Ok(draft) => {
                        job.status = AiJobStatus::ReviewRequired;
                        job.draft = Some(draft);
                    }
                    Err(error) => {
                        job.status = AiJobStatus::Failed;
                        job.error = Some(format!("{error:#}"));
                    }
                }
            });
        });
        Ok(id)
    }

    pub fn get(&self, id: &str) -> Option<AiJobView> {
        self.jobs
            .lock()
            .expect("AI jobs mutex poisoned")
            .get(id)
            .map(|job| AiJobView {
                id: id.to_owned(),
                status: job.status.clone(),
                error: job.error.clone(),
                draft: job.draft.clone(),
            })
    }

    pub fn cancel(&self, id: &str) -> bool {
        let Some(job) = self
            .jobs
            .lock()
            .expect("AI jobs mutex poisoned")
            .get_mut(id)
            .map(|job| {
                if matches!(
                    job.status,
                    AiJobStatus::ReviewRequired | AiJobStatus::Failed | AiJobStatus::Cancelled
                ) {
                    return false;
                }
                job.cancelled = true;
                job.status = AiJobStatus::Cancelled;
                true
            })
        else {
            return false;
        };
        job
    }
}

fn draft_from(config: ModelConfig, source: &str, context: &str) -> Result<AiDraft> {
    let draft: Draft = generate_from_text(&config, source, context)?;
    let song = draft.song()?;
    Ok(AiDraft {
        yaml: draft.yaml,
        song,
    })
}

fn update_job(
    jobs: &Arc<Mutex<HashMap<String, AiJob>>>,
    id: &str,
    update: impl FnOnce(&mut AiJob),
) {
    if let Some(job) = jobs.lock().expect("AI jobs mutex poisoned").get_mut(id) {
        update(job);
    }
}

fn is_cancelled(jobs: &Arc<Mutex<HashMap<String, AiJob>>>, id: &str) -> bool {
    jobs.lock()
        .expect("AI jobs mutex poisoned")
        .get(id)
        .is_some_and(|job| job.cancelled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        io::{Read, Write},
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };

    fn wait_for_terminal(manager: &AiJobManager, id: &str) -> AiJobView {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let job = manager.get(id).unwrap();
            if matches!(
                job.status,
                AiJobStatus::ReviewRequired | AiJobStatus::Failed | AiJobStatus::Cancelled
            ) {
                return job;
            }
            assert!(Instant::now() < deadline, "AI job did not finish");
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn model_server(response: String) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            let mut chunk = [0; 4096];
            loop {
                let count = stream.read(&mut chunk).unwrap();
                if count == 0 {
                    break;
                }
                request.extend_from_slice(&chunk[..count]);
                if request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                    break;
                }
            }
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                response.len(),
                response
            )
            .unwrap();
        });
        format!("http://{address}/v1")
    }

    fn manager(base_url: &str) -> (tempfile::TempDir, AiJobManager) {
        let directory = tempfile::tempdir().unwrap();
        let config = directory.path().join("model.json");
        fs::write(
            &config,
            format!(r#"{{"base_url":"{base_url}","api_key":"test-key","model":"test-model"}}"#),
        )
        .unwrap();
        let manager = AiJobManager::new(config);
        (directory, manager)
    }

    #[test]
    fn job_finishes_with_reviewable_draft() {
        let body = serde_json::json!({
            "choices": [{
                "message": {"content": include_str!("../examples/practice-song.yaml")},
                "finish_reason": "stop"
            }]
        })
        .to_string();
        let base_url = model_server(body);
        let (directory, manager) = manager(&base_url);
        let id = manager
            .start(
                "Original practice cue: stop at the end.".into(),
                "keyboard, focus on cues".into(),
            )
            .unwrap();
        let job = wait_for_terminal(&manager, &id);
        assert!(matches!(job.status, AiJobStatus::ReviewRequired));
        assert_eq!(job.draft.unwrap().song.id, "example.practice");
        assert_eq!(
            fs::read_dir(directory.path()).unwrap().count(),
            1,
            "AI jobs must not create song files"
        );
    }

    #[test]
    fn job_reports_invalid_model_output_without_writing() {
        let body = serde_json::json!({
            "choices": [{
                "message": {"content": "schema_version: 99"},
                "finish_reason": "stop"
            }]
        })
        .to_string();
        let base_url = model_server(body);
        let (_directory, manager) = manager(&base_url);
        let id = manager.start("A source".into(), "guitar".into()).unwrap();
        let job = wait_for_terminal(&manager, &id);
        assert!(matches!(job.status, AiJobStatus::Failed));
        assert!(job.error.unwrap().contains("valid song card"));
        assert!(job.draft.is_none());
    }

    #[test]
    fn rejects_oversized_source_and_cancels_active_job() {
        let (_directory, manager) = manager("http://127.0.0.1:9/v1");
        assert!(
            manager
                .start("x".repeat(512 * 1024 + 1), "guitar".into())
                .is_err()
        );
        let id = manager.start("A source".into(), "guitar".into()).unwrap();
        assert!(manager.cancel(&id));
        assert!(matches!(
            manager.get(&id).unwrap().status,
            AiJobStatus::Cancelled
        ));
        assert!(!manager.cancel(&id));
    }
}
