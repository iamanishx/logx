use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub r2_account_id: String,
    pub r2_access_key_id: String,
    pub r2_secret_access_key: String,
    pub r2_bucket_name: String,
    pub port: u16,
    pub log_dir: String,
}

impl Config {
    pub fn load() -> Self {
        dotenv::dotenv().ok();
        
        let r2_account_id = env::var("R2_ACCOUNT_ID").expect("R2_ACCOUNT_ID must be set");
        let r2_access_key_id = env::var("R2_ACCESS_KEY_ID").expect("R2_ACCESS_KEY_ID must be set");
        let r2_secret_access_key = env::var("R2_SECRET_ACCESS_KEY").expect("R2_SECRET_ACCESS_KEY must be set");
        let r2_bucket_name = env::var("R2_BUCKET_NAME").expect("R2_BUCKET_NAME must be set");
        
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(3000);
            
        let log_dir = env::var("LOG_DIR").unwrap_or_else(|_| "logs".to_string());
        
        Self {
            r2_account_id,
            r2_access_key_id,
            r2_secret_access_key,
            r2_bucket_name,
            port,
            log_dir,
        }
    }
}
