use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::time::Duration;
use thiserror::Error;

/// Canonical list of all 56 A-Parser HTTP JSON API v2 actions across 11 domains.
pub const ALL_API_V2_ACTIONS: [&str; 56] = [
    // server (4)
    "server.ping",
    "server.info",
    "server.update",
    "server.restart",
    // config (3)
    "config.get",
    "config.update",
    "config.updateAdvanced",
    // requests (2)
    "requests.run",
    "requests.batch",
    // parserTest (3)
    "parserTest.start",
    "parserTest.getState",
    "parserTest.stop",
    // templates (3)
    "templates.test",
    "templates.getTools",
    "templates.setTools",
    // tasks (14)
    "tasks.list",
    "tasks.create",
    "tasks.get",
    "tasks.getBatch",
    "tasks.getConfig",
    "tasks.update",
    "tasks.control",
    "tasks.move",
    "tasks.clearCompleted",
    "tasks.getResults",
    "tasks.getResultsLink",
    "tasks.deleteResults",
    "tasks.listLogged",
    "tasks.getLogs",
    // parsers (8)
    "parsers.list",
    "parsers.getInfo",
    "parsers.getAccounts",
    "parsers.listFiles",
    "parsers.readFile",
    "parsers.writeFile",
    "parsers.create",
    "parsers.delete",
    // presets (6)
    "presets.list",
    "presets.get",
    "presets.set",
    "presets.delete",
    "presets.rename",
    "presets.setCategory",
    // proxies (6)
    "proxies.list",
    "proxies.listCheckers",
    "proxies.setCheckerEnabled",
    "proxies.restartChecker",
    "proxies.setCheckerPreset",
    "proxies.deleteCheckerPreset",
    // scheduler (4)
    "scheduler.list",
    "scheduler.upsert",
    "scheduler.setActive",
    "scheduler.delete",
    // files (3)
    "files.list",
    "files.writeQuery",
    "files.readResult",
];

pub const ALL_API_ACTIONS: [&str; 56] = ALL_API_V2_ACTIONS;

/// Normalize a base URL, /API, or /API/v2 URL into POST /API/v2.
pub fn resolve_api_v2_endpoint(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return "http://127.0.0.1:9091/API/v2".to_string();
    }
    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };
    if with_scheme.ends_with("/API/v2") {
        with_scheme
    } else if with_scheme.ends_with("/API") {
        format!("{with_scheme}/v2")
    } else {
        format!("{with_scheme}/API/v2")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthMode {
    Body,
    Bearer,
    ApiKey,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorBody {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse {
    pub success: bool,
    pub data: Option<Value>,
    pub error: Option<ApiErrorBody>,
}

#[derive(Debug, Error)]
pub enum AParserError {
    #[error("HTTP transport error: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("A-Parser API v2 error on {action} [{code}] (HTTP {http_status}): {message}")]
    Api {
        action: String,
        code: String,
        message: String,
        http_status: u16,
    },
}

#[derive(Debug, Clone)]
pub struct AParserClient {
    url: String,
    password: String,
    auth_mode: AuthMode,
    http: reqwest::Client,
}

impl AParserClient {
    pub fn new(url: impl AsRef<str>, password: impl Into<String>) -> Self {
        Self::with_options(url, password, AuthMode::Body, Duration::from_secs(120))
    }

    pub fn with_options(
        url: impl AsRef<str>,
        password: impl Into<String>,
        auth_mode: AuthMode,
        timeout: Duration,
    ) -> Self {
        let http = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .expect("reqwest client build");
        Self {
            url: resolve_api_v2_endpoint(url.as_ref()),
            password: password.into(),
            auth_mode,
            http,
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub async fn call(&self, action: &str, data: Option<Value>) -> Result<ApiResponse, AParserError> {
        let mut payload = Map::new();
        payload.insert("action".to_string(), Value::String(action.to_string()));
        if self.auth_mode == AuthMode::Body {
            payload.insert("password".to_string(), Value::String(self.password.clone()));
        }
        if let Some(d) = data {
            payload.insert("data".to_string(), d);
        }

        let mut req = self
            .http
            .post(&self.url)
            .header("Content-Type", "application/json; charset=utf-8")
            .json(&Value::Object(payload));

        if self.auth_mode == AuthMode::Bearer && !self.password.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", self.password));
        } else if self.auth_mode == AuthMode::ApiKey && !self.password.is_empty() {
            req = req.header("X-API-Key", &self.password);
        }

        let res = req.send().await?;
        let http_status = res.status().as_u16();
        let text = res.text().await?;
        let parsed: ApiResponse = serde_json::from_str(&text)?;

        if http_status >= 400 || !parsed.success {
            let (code, message) = match &parsed.error {
                Some(e) => (e.code.clone(), e.message.clone()),
                None => (String::from("API_ERROR"), format!("HTTP {http_status}")),
            };
            return Err(AParserError::Api {
                action: action.to_string(),
                code,
                message,
                http_status,
            });
        }

        Ok(parsed)
    }

    // server.* (4)
    pub async fn server_ping(&self) -> Result<ApiResponse, AParserError> { self.call("server.ping", None).await }
    pub async fn server_info(&self) -> Result<ApiResponse, AParserError> { self.call("server.info", None).await }
    pub async fn server_update(&self) -> Result<ApiResponse, AParserError> { self.call("server.update", None).await }
    pub async fn server_restart(&self) -> Result<ApiResponse, AParserError> { self.call("server.restart", None).await }

    // config.* (3)
    pub async fn config_get(&self) -> Result<ApiResponse, AParserError> { self.call("config.get", None).await }
    pub async fn config_update(&self, patch: Value) -> Result<ApiResponse, AParserError> { self.call("config.update", Some(patch)).await }
    pub async fn config_update_advanced(&self, settings: Value) -> Result<ApiResponse, AParserError> { self.call("config.updateAdvanced", Some(settings)).await }

    // requests.* (2)
    pub async fn requests_run(&self, params: Value) -> Result<ApiResponse, AParserError> { self.call("requests.run", Some(params)).await }
    pub async fn requests_batch(&self, params: Value) -> Result<ApiResponse, AParserError> { self.call("requests.batch", Some(params)).await }

    // parserTest.* (3)
    pub async fn parser_test_start(&self, params: Value) -> Result<ApiResponse, AParserError> { self.call("parserTest.start", Some(params)).await }
    pub async fn parser_test_get_state(&self, uid: &str) -> Result<ApiResponse, AParserError> { self.call("parserTest.getState", Some(json!({ "uid": uid }))).await }
    pub async fn parser_test_stop(&self, uid: &str) -> Result<ApiResponse, AParserError> { self.call("parserTest.stop", Some(json!({ "uid": uid }))).await }

    // templates.* (3)
    pub async fn templates_test(&self, params: Value) -> Result<ApiResponse, AParserError> { self.call("templates.test", Some(params)).await }
    pub async fn templates_get_tools(&self) -> Result<ApiResponse, AParserError> { self.call("templates.getTools", None).await }
    pub async fn templates_set_tools(&self, content: &str) -> Result<ApiResponse, AParserError> { self.call("templates.setTools", Some(json!({ "content": content }))).await }

    // tasks.* (14)
    pub async fn tasks_list(&self, params: Value) -> Result<ApiResponse, AParserError> { self.call("tasks.list", Some(params)).await }
    pub async fn tasks_create(&self, params: Value) -> Result<ApiResponse, AParserError> { self.call("tasks.create", Some(params)).await }
    pub async fn tasks_get(&self, task_id: i64, include_config: bool) -> Result<ApiResponse, AParserError> { self.call("tasks.get", Some(json!({ "taskId": task_id, "includeConfig": include_config }))).await }
    pub async fn tasks_get_batch(&self, task_ids: &[i64]) -> Result<ApiResponse, AParserError> { self.call("tasks.getBatch", Some(json!({ "taskIds": task_ids }))).await }
    pub async fn tasks_get_config(&self, task_id: i64) -> Result<ApiResponse, AParserError> { self.call("tasks.getConfig", Some(json!({ "taskId": task_id }))).await }
    pub async fn tasks_update(&self, task_id: i64, config: Value) -> Result<ApiResponse, AParserError> { self.call("tasks.update", Some(json!({ "taskId": task_id, "config": config }))).await }
    pub async fn tasks_control(&self, task_id: i64, command: &str) -> Result<ApiResponse, AParserError> { self.call("tasks.control", Some(json!({ "taskId": task_id, "command": command }))).await }
    pub async fn tasks_move(&self, task_id: i64, direction: &str) -> Result<ApiResponse, AParserError> { self.call("tasks.move", Some(json!({ "taskId": task_id, "direction": direction }))).await }
    pub async fn tasks_clear_completed(&self, delete_results_files: bool) -> Result<ApiResponse, AParserError> { self.call("tasks.clearCompleted", Some(json!({ "deleteResultsFiles": delete_results_files }))).await }
    pub async fn tasks_get_results(&self, task_id: i64, max_lines: Option<u32>, max_bytes: Option<u32>) -> Result<ApiResponse, AParserError> {
        let mut m = Map::new();
        m.insert("taskId".into(), json!(task_id));
        if let Some(v) = max_lines { m.insert("maxLines".into(), json!(v)); }
        if let Some(v) = max_bytes { m.insert("maxBytes".into(), json!(v)); }
        self.call("tasks.getResults", Some(Value::Object(m))).await
    }
    pub async fn tasks_get_results_link(&self, task_id: i64) -> Result<ApiResponse, AParserError> { self.call("tasks.getResultsLink", Some(json!({ "taskId": task_id }))).await }
    pub async fn tasks_delete_results(&self, task_id: i64) -> Result<ApiResponse, AParserError> { self.call("tasks.deleteResults", Some(json!({ "taskId": task_id }))).await }
    pub async fn tasks_list_logged(&self) -> Result<ApiResponse, AParserError> { self.call("tasks.listLogged", None).await }
    pub async fn tasks_get_logs(&self, params: Value) -> Result<ApiResponse, AParserError> { self.call("tasks.getLogs", Some(params)).await }

    // parsers.* (8)
    pub async fn parsers_list(&self, params: Value) -> Result<ApiResponse, AParserError> { self.call("parsers.list", Some(params)).await }
    pub async fn parsers_get_info(&self, parser: &str) -> Result<ApiResponse, AParserError> { self.call("parsers.getInfo", Some(json!({ "parser": parser }))).await }
    pub async fn parsers_get_accounts(&self) -> Result<ApiResponse, AParserError> { self.call("parsers.getAccounts", None).await }
    pub async fn parsers_list_files(&self, parser: &str) -> Result<ApiResponse, AParserError> { self.call("parsers.listFiles", Some(json!({ "parser": parser }))).await }
    pub async fn parsers_read_file(&self, parser: &str, file: &str) -> Result<ApiResponse, AParserError> { self.call("parsers.readFile", Some(json!({ "parser": parser, "file": file }))).await }
    pub async fn parsers_write_file(&self, parser: &str, file: &str, content: &str) -> Result<ApiResponse, AParserError> { self.call("parsers.writeFile", Some(json!({ "parser": parser, "file": file, "content": content }))).await }
    pub async fn parsers_create(&self, parser: &str, parser_type: Option<&str>) -> Result<ApiResponse, AParserError> {
        let mut m = Map::new();
        m.insert("parser".into(), json!(parser));
        if let Some(t) = parser_type { m.insert("type".into(), json!(t)); }
        self.call("parsers.create", Some(Value::Object(m))).await
    }
    pub async fn parsers_delete(&self, parser: &str) -> Result<ApiResponse, AParserError> { self.call("parsers.delete", Some(json!({ "parser": parser }))).await }

    // presets.* (6)
    pub async fn presets_list(&self, kind: &str, parser: Option<&str>) -> Result<ApiResponse, AParserError> {
        let mut m = Map::new();
        m.insert("kind".into(), json!(kind));
        if let Some(p) = parser { m.insert("parser".into(), json!(p)); }
        self.call("presets.list", Some(Value::Object(m))).await
    }
    pub async fn presets_get(&self, kind: &str, preset: &str, parser: Option<&str>) -> Result<ApiResponse, AParserError> {
        let mut m = Map::new();
        m.insert("kind".into(), json!(kind));
        m.insert("preset".into(), json!(preset));
        if let Some(p) = parser { m.insert("parser".into(), json!(p)); }
        self.call("presets.get", Some(Value::Object(m))).await
    }
    pub async fn presets_set(&self, kind: &str, preset: &str, values: Value, parser: Option<&str>) -> Result<ApiResponse, AParserError> {
        let mut m = Map::new();
        m.insert("kind".into(), json!(kind));
        m.insert("preset".into(), json!(preset));
        m.insert("values".into(), values);
        if let Some(p) = parser { m.insert("parser".into(), json!(p)); }
        self.call("presets.set", Some(Value::Object(m))).await
    }
    pub async fn presets_delete(&self, kind: &str, preset: &str, parser: Option<&str>) -> Result<ApiResponse, AParserError> {
        let mut m = Map::new();
        m.insert("kind".into(), json!(kind));
        m.insert("preset".into(), json!(preset));
        if let Some(p) = parser { m.insert("parser".into(), json!(p)); }
        self.call("presets.delete", Some(Value::Object(m))).await
    }
    pub async fn presets_rename(&self, old_name: &str, new_name: &str) -> Result<ApiResponse, AParserError> { self.call("presets.rename", Some(json!({ "oldName": old_name, "newName": new_name }))).await }
    pub async fn presets_set_category(&self, preset: &str, category: Value) -> Result<ApiResponse, AParserError> { self.call("presets.setCategory", Some(json!({ "preset": preset, "category": category }))).await }

    // proxies.* (6)
    pub async fn proxies_list(&self, checkers: Option<&[&str]>) -> Result<ApiResponse, AParserError> { self.call("proxies.list", checkers.map(|c| json!({ "checkers": c }))).await }
    pub async fn proxies_list_checkers(&self) -> Result<ApiResponse, AParserError> { self.call("proxies.listCheckers", None).await }
    pub async fn proxies_set_checker_enabled(&self, checker: &str, enabled: bool) -> Result<ApiResponse, AParserError> { self.call("proxies.setCheckerEnabled", Some(json!({ "checker": checker, "enabled": enabled }))).await }
    pub async fn proxies_restart_checker(&self, checker: &str) -> Result<ApiResponse, AParserError> { self.call("proxies.restartChecker", Some(json!({ "checker": checker }))).await }
    pub async fn proxies_set_checker_preset(&self, checker: &str, values: Value) -> Result<ApiResponse, AParserError> { self.call("proxies.setCheckerPreset", Some(json!({ "checker": checker, "values": values }))).await }
    pub async fn proxies_delete_checker_preset(&self, checker: &str) -> Result<ApiResponse, AParserError> { self.call("proxies.deleteCheckerPreset", Some(json!({ "checker": checker }))).await }

    // scheduler.* (4)
    pub async fn scheduler_list(&self) -> Result<ApiResponse, AParserError> { self.call("scheduler.list", None).await }
    pub async fn scheduler_upsert(&self, params: Value) -> Result<ApiResponse, AParserError> { self.call("scheduler.upsert", Some(params)).await }
    pub async fn scheduler_set_active(&self, schedule_id: i64, active: bool) -> Result<ApiResponse, AParserError> { self.call("scheduler.setActive", Some(json!({ "scheduleId": schedule_id, "active": active }))).await }
    pub async fn scheduler_delete(&self, schedule_id: i64) -> Result<ApiResponse, AParserError> { self.call("scheduler.delete", Some(json!({ "scheduleId": schedule_id }))).await }

    // files.* (3)
    pub async fn files_list(&self, root: &str, path: Option<&str>, limit: Option<u32>) -> Result<ApiResponse, AParserError> {
        let mut m = Map::new();
        m.insert("root".into(), json!(root));
        if let Some(p) = path { m.insert("path".into(), json!(p)); }
        if let Some(l) = limit { m.insert("limit".into(), json!(l)); }
        self.call("files.list", Some(Value::Object(m))).await
    }
    pub async fn files_write_query(&self, path: &str, content: &str, append: bool) -> Result<ApiResponse, AParserError> { self.call("files.writeQuery", Some(json!({ "path": path, "content": content, "append": append }))).await }
    pub async fn files_read_result(&self, path: &str, max_lines: Option<u32>, max_bytes: Option<u32>) -> Result<ApiResponse, AParserError> {
        let mut m = Map::new();
        m.insert("path".into(), json!(path));
        if let Some(v) = max_lines { m.insert("maxLines".into(), json!(v)); }
        if let Some(v) = max_bytes { m.insert("maxBytes".into(), json!(v)); }
        self.call("files.readResult", Some(Value::Object(m))).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn spawn_mock_server() -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let seen = Arc::new(Mutex::new(Vec::<String>::new()));
        let seen_clone = Arc::clone(&seen);

        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else { break };
                let seen_inner = Arc::clone(&seen_clone);
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 65536];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    if n == 0 { return; }
                    let raw = String::from_utf8_lossy(&buf[..n]);
                    let body = raw.split("\r\n\r\n").nth(1).unwrap_or("{}");
                    let parsed: Value = serde_json::from_str(body).unwrap_or(json!({}));
                    if let Some(act) = parsed.get("action").and_then(|v| v.as_str()) {
                        seen_inner.lock().unwrap().push(act.to_string());
                    }
                    let resp_body = r#"{"success":true,"data":{"ok":true}}"#;
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        resp_body.len(),
                        resp_body
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                });
            }
        });

        (format!("http://{addr}"), seen)
    }

    #[test]
    fn resolves_v2_endpoint() {
        assert_eq!(resolve_api_v2_endpoint("http://127.0.0.1:9091"), "http://127.0.0.1:9091/API/v2");
        assert_eq!(resolve_api_v2_endpoint("http://127.0.0.1:9091/API"), "http://127.0.0.1:9091/API/v2");
        assert_eq!(resolve_api_v2_endpoint("http://127.0.0.1:9091/API/v2"), "http://127.0.0.1:9091/API/v2");
    }

    #[tokio::test]
    async fn executes_all_56_api_v2_actions() {
        let (url, seen) = spawn_mock_server().await;
        let c = AParserClient::with_options(&url, "pw", AuthMode::Bearer, Duration::from_secs(10));

        // server (4)
        c.server_ping().await.unwrap();
        c.server_info().await.unwrap();
        c.server_update().await.unwrap();
        c.server_restart().await.unwrap();
        // config (3)
        c.config_get().await.unwrap();
        c.config_update(json!({"threadsLimit": 200})).await.unwrap();
        c.config_update_advanced(json!({"crlf": 1})).await.unwrap();
        // requests (2)
        c.requests_run(json!({"parser": "SE::Google", "query": "test"})).await.unwrap();
        c.requests_batch(json!({"parser": "SE::Google", "queries": ["q1"]})).await.unwrap();
        // parserTest (3)
        c.parser_test_start(json!({"parser": "SE::Google", "query": "test"})).await.unwrap();
        c.parser_test_get_state("uid-1").await.unwrap();
        c.parser_test_stop("uid-1").await.unwrap();
        // templates (3)
        c.templates_test(json!({"template": "[% a %]", "json": "{\"a\":1}"})).await.unwrap();
        c.templates_get_tools().await.unwrap();
        c.templates_set_tools("function f() {}").await.unwrap();
        // tasks (14)
        c.tasks_list(json!({"status": "active"})).await.unwrap();
        c.tasks_create(json!({"queries": ["q1"]})).await.unwrap();
        c.tasks_get(10, true).await.unwrap();
        c.tasks_get_batch(&[10, 11]).await.unwrap();
        c.tasks_get_config(10).await.unwrap();
        c.tasks_update(10, json!({"prio": 3})).await.unwrap();
        c.tasks_control(10, "pause").await.unwrap();
        c.tasks_move(10, "up").await.unwrap();
        c.tasks_clear_completed(false).await.unwrap();
        c.tasks_get_results(10, Some(20), None).await.unwrap();
        c.tasks_get_results_link(10).await.unwrap();
        c.tasks_delete_results(10).await.unwrap();
        c.tasks_list_logged().await.unwrap();
        c.tasks_get_logs(json!({"taskId": 10})).await.unwrap();
        // parsers (8)
        c.parsers_list(json!({"editableOnly": true})).await.unwrap();
        c.parsers_get_info("SE::Google").await.unwrap();
        c.parsers_get_accounts().await.unwrap();
        c.parsers_list_files("JS::Custom").await.unwrap();
        c.parsers_read_file("JS::Custom", "Custom.ts").await.unwrap();
        c.parsers_write_file("JS::Custom", "Custom.ts", "export {}").await.unwrap();
        c.parsers_create("JS::New", Some("ts_v2")).await.unwrap();
        c.parsers_delete("JS::New").await.unwrap();
        // presets (6)
        c.presets_list("parser", Some("SE::Google")).await.unwrap();
        c.presets_get("parser", "default", Some("SE::Google")).await.unwrap();
        c.presets_set("parser", "fast", json!({"pagecount": "1"}), Some("SE::Google")).await.unwrap();
        c.presets_delete("parser", "fast", Some("SE::Google")).await.unwrap();
        c.presets_rename("Old", "New").await.unwrap();
        c.presets_set_category("New", json!([{"text": "SEO", "expanded": true}])).await.unwrap();
        // proxies (6)
        c.proxies_list(Some(&["default"])).await.unwrap();
        c.proxies_list_checkers().await.unwrap();
        c.proxies_set_checker_enabled("default", true).await.unwrap();
        c.proxies_restart_checker("default").await.unwrap();
        c.proxies_set_checker_preset("default", json!({"sources": "http://u:p@1.2.3.4:8080"})).await.unwrap();
        c.proxies_delete_checker_preset("temp").await.unwrap();
        // scheduler (4)
        c.scheduler_list().await.unwrap();
        c.scheduler_upsert(json!({"scheduleId": 0, "name": "Hourly", "config": "default", "nextRun": 1700000000, "interval": 3600, "limit": 0, "active": true, "unique": true})).await.unwrap();
        c.scheduler_set_active(1, false).await.unwrap();
        c.scheduler_delete(1).await.unwrap();
        // files (3)
        c.files_list("queries", None, None).await.unwrap();
        c.files_write_query("batch.txt", "a\nb\n", false).await.unwrap();
        c.files_read_result("out.txt", Some(10), None).await.unwrap();

        let mut got = seen.lock().unwrap().clone();
        got.sort();
        let mut want: Vec<String> = ALL_API_V2_ACTIONS.iter().map(|s| s.to_string()).collect();
        want.sort();
        assert_eq!(got.len(), 56);
        assert_eq!(got, want);
    }
}
