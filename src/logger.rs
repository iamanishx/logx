use tokio::sync::mpsc;
use tokio::fs::{OpenOptions, create_dir_all};
use tokio::io::AsyncWriteExt;
use chrono::Utc;
use serde_json::Value;
use std::path::PathBuf;

pub type LogSender = mpsc::Sender<Value>;

pub struct Logger {
    receiver: mpsc::Receiver<Value>,
    log_dir: PathBuf,
}

impl Logger {
    pub fn new(log_dir: String) -> (Self, LogSender) {
        let (sender, receiver) = mpsc::channel(10_000);
        let log_dir = PathBuf::from(log_dir);
        (Self { receiver, log_dir }, sender)
    }

    pub async fn run(mut self) {
        create_dir_all(&self.log_dir).await.ok();

        while let Some(msg) = self.receiver.recv().await {
            let today = Utc::now().format("%Y-%m-%d").to_string();
            let file_path = self.log_dir.join(format!("{}.jsonl", today));

            let mut serialized = match serde_json::to_vec(&msg) {
                Ok(bytes) => bytes,
                Err(_) => continue,
            };
            serialized.push(b'\n');

            let mut file = match OpenOptions::new()
                .create(true)
                .append(true)
                .open(&file_path)
                .await
            {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("Failed to open log file {:?}: {}", file_path, e);
                    continue;
                }
            };

            if let Err(e) = file.write_all(&serialized).await {
                eprintln!("Failed to write log to {:?}: {}", file_path, e);
            }
        }
    }
}
