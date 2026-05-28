use axum::{routing::{get, post}, Router};
use std::fs;
use chrono::Utc;
use serde_json::{json, Value};
use tokio::net::TcpListener;
use logx::logger::Logger;
use logx::route::{ingest_logs, get_logs, AppState};



async fn spawn_test_server(log_dir: String) -> (String, tokio::task::JoinHandle<()>) {
    let (logger_worker, log_sender) = Logger::new(log_dir.clone());
    tokio::spawn(logger_worker.run());

    let state = AppState {
        log_sender,
        log_dir,
    };

    let app = Router::new()
        .route("/logs", post(ingest_logs))
        .route("/logs/:date", get(get_logs))
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server_handle = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    (format!("http://{}", addr), server_handle)
}

#[tokio::test]
async fn test_full_http_logging_pipeline() {
    let test_dir = format!("target/test_logs_{}", Utc::now().timestamp_micros());
    tokio::fs::create_dir_all(&test_dir).await.unwrap();

    let (base_url, server_handle) = spawn_test_server(test_dir.clone()).await;

    let client = reqwest::Client::new();

    let log1 = json!({"id": "tx_101", "level": "INFO", "message": "payment processed"});
    let res = client.post(format!("{}/logs", base_url))
        .json(&log1)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), reqwest::StatusCode::ACCEPTED);

    let log_batch = json!([
        {"id": "tx_102", "level": "WARN", "message": "retry connection"},
        {"id": "tx_101", "level": "INFO", "message": "receipt sent"}
    ]);
    let res = client.post(format!("{}/logs", base_url))
        .json(&log_batch)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), reqwest::StatusCode::ACCEPTED);

    tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;

    let today = Utc::now().format("%Y-%m-%d").to_string();
    let res = client.get(format!("{}/logs/{}", base_url, today))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), reqwest::StatusCode::OK);
    
    let all_logs: Vec<Value> = res.json().await.unwrap();
    assert_eq!(all_logs.len(), 3);
    assert_eq!(all_logs[0]["id"], "tx_101");
    assert_eq!(all_logs[1]["id"], "tx_102");
    assert_eq!(all_logs[2]["id"], "tx_101");

    let res_filtered = client.get(format!("{}/logs/{}?id=tx_101", base_url, today))
        .send()
        .await
        .unwrap();
    assert_eq!(res_filtered.status(), reqwest::StatusCode::OK);
    
    let filtered_logs: Vec<Value> = res_filtered.json().await.unwrap();
    assert_eq!(filtered_logs.len(), 2);
    assert_eq!(filtered_logs[0]["message"], "payment processed");
    assert_eq!(filtered_logs[1]["message"], "receipt sent");

    server_handle.abort();
    let _ = fs::remove_dir_all(test_dir);
}
