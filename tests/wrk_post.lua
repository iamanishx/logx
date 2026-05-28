wrk.method = "POST"
wrk.body   = '{"id": "stress_tx", "level": "INFO", "message": "wrk stress test"}'
wrk.headers["Content-Type"] = "application/json"
