# logx

A lightweight, super fast JSONL log ingestion server built in Rust with Axum. It
partitions logs day-by-day and periodically syncs completed logs to Cloudflare
R2. No database needed.

## Setup

Create a `.env` file in the root directory:

```env
PORT=3000
LOG_DIR=logs
R2_ACCOUNT_ID=your_account_id
R2_ACCESS_KEY_ID=your_access_key
R2_SECRET_ACCESS_KEY=your_secret_key
R2_BUCKET_NAME=your_bucket_name
```

## Running the app

```bash
cargo run
```

## Testing

```bash
cargo test
```

## Ingesting Logs

### Send a single log

```bash
curl -X POST http://localhost:3000/logs \
  -H "Content-Type: application/json" \
  -d '{"id": "tx_101", "level": "INFO", "message": "payment processed"}'
```

### Send a batch of logs

```bash
curl -X POST http://localhost:3000/logs \
  -H "Content-Type: application/json" \
  -d '[
    {"id": "tx_102", "level": "WARN", "message": "retry connection"},
    {"id": "tx_101", "level": "INFO", "message": "receipt sent"}
  ]'
```

## Querying Logs

### Get all logs for a day

```bash
curl http://localhost:3000/logs/2026-05-28
```

### Get logs filtered by an ID

```bash
curl http://localhost:3000/logs/2026-05-28?id=tx_101
```
