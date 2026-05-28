use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use tokio::time::{interval, Duration};

use logx::config::Config;
use logx::logger::Logger;
use logx::r2::R2Client;
use logx::route::{ingest_logs, get_logs, AppState};




#[tokio::main]
async fn main() {
    let config = Config::load();

    let (logger_worker, log_sender) = Logger::new(config.log_dir.clone());
    tokio::spawn(logger_worker.run());

    let r2_client = R2Client::new(&config).await;
    let r2_client_clone = r2_client.clone();
    
    tokio::spawn(async move {
        let mut sync_interval = interval(Duration::from_secs(600));
        loop {
            sync_interval.tick().await;
            r2_client_clone.sync_historical_logs().await;
        }
    });

    let state = AppState {
        log_sender,
        log_dir: config.log_dir.clone(),
    };

    let app = Router::new()
        .route("/logs", post(ingest_logs))
        .route("/logs/:date", get(get_logs))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    println!("Server running on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}