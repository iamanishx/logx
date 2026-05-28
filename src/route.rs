use axum::{
    extract::{Path, Query, State},
    response::Json,
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::Value;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader};
use std::path::PathBuf;
use crate::logger::LogSender;

#[derive(Clone)]
pub struct AppState {
    pub log_sender: LogSender,
    pub log_dir: String,
}

#[derive(Deserialize)]
pub struct LogQuery {
    pub id: Option<String>,
}

pub async fn ingest_logs(
    State(state): State<AppState>,
    Json(payload): Json<Value>,
) -> StatusCode {
    match payload {
        Value::Array(arr) => {
            for item in arr {
                if state.log_sender.send(item).await.is_err() {
                    return StatusCode::INTERNAL_SERVER_ERROR;
                }
            }
        }
        Value::Object(_) => {
            if state.log_sender.send(payload).await.is_err() {
                return StatusCode::INTERNAL_SERVER_ERROR;
            }
        }
        _ => return StatusCode::BAD_REQUEST,
    }
    StatusCode::ACCEPTED
}

pub async fn get_logs(
    State(state): State<AppState>,
    Path(date): Path<String>,
    Query(query): Query<LogQuery>,
) -> Result<Json<Vec<Value>>, (StatusCode, String)> {
    let file_path = PathBuf::from(&state.log_dir).join(format!("{}.jsonl", date));

    let file = match File::open(&file_path).await {
        Ok(f) => f,
        Err(_) => return Err((StatusCode::NOT_FOUND, format!("No logs found for date {}", date))),
    };

    let mut reader = BufReader::new(file).lines();
    let mut matching_logs = Vec::new();

    while let Ok(Some(line)) = reader.next_line().await {
        let msg: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        if let Some(target_id) = &query.id {
            let msg_id = msg.get("id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .or_else(|| msg.get("id").and_then(|v| v.as_i64()).map(|i| i.to_string()));

            if let Some(id_str) = msg_id {
                if id_str == *target_id {
                    matching_logs.push(msg);
                }
            }
        } else {
            matching_logs.push(msg);
        }
    }

    Ok(Json(matching_logs))
}
