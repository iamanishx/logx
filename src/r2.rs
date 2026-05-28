use aws_config::BehaviorVersion;
use aws_sdk_s3::config::{Credentials, Region};
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::Client as S3Client;
use std::path::Path;
use tokio::fs::{read_dir, remove_file};
use chrono::Utc;
use crate::config::Config;

#[derive(Clone, Debug)]
pub struct R2Client {
    client: S3Client,
    bucket: String,
    log_dir: String,
}

impl R2Client {
    pub async fn new(config: &Config) -> Self {
        let credentials = Credentials::new(
            &config.r2_access_key_id,
            &config.r2_secret_access_key,
            None,
            None,
            "StaticCredentials",
        );

        let endpoint_url = format!("https://{}.r2.cloudflarestorage.com", config.r2_account_id);

        let sdk_config = aws_config::defaults(BehaviorVersion::latest())
            .credentials_provider(credentials)
            .region(Region::new("auto"))
            .endpoint_url(endpoint_url)
            .load()
            .await;

        let client = S3Client::new(&sdk_config);

        Self {
            client,
            bucket: config.r2_bucket_name.clone(),
            log_dir: config.log_dir.clone(),
        }
    }

    pub async fn upload_file(&self, local_path: &Path, s3_key: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let stream = ByteStream::from_path(local_path).await?;

        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(s3_key)
            .body(stream)
            .send()
            .await?;

        Ok(())
    }


    pub async fn sync_historical_logs(&self) {
        let mut entries = match read_dir(&self.log_dir).await {
            Ok(e) => e,
            Err(_) => return,
        };

        let today = Utc::now().format("%Y-%m-%d").to_string();

        while let Ok(Some(entry)) = entries.next_entry().await {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            if let Some(file_name) = path.file_name().and_then(|f| f.to_str()) {
                if file_name.ends_with(".jsonl") {
                    let date_part = file_name.trim_end_matches(".jsonl");
                    if date_part != today {
                        let s3_key = format!("logs/{}/{}", date_part, file_name);
                        println!("Syncing older log file {:?} to R2 as {}", path, s3_key);
                        match self.upload_file(&path, &s3_key).await {
                            Ok(_) => {
                                println!("Successfully synced {:?}, deleting local file", path);
                                let _ = remove_file(path).await;
                            }
                            Err(e) => {
                                eprintln!("Failed to sync log file {:?} to R2: {}", path, e);
                            }
                        }
                    }
                }
            }
        }
    }
}
