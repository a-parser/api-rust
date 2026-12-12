# a-parser (Rust)

Official async **Rust** crate for **[A-Parser](https://a-parser.com/en/)** HTTP JSON API v2 (`POST /API/v2`, all **56 actions** across **11 domains**).

Built on `reqwest` (with `rustls-tls`, zero OpenSSL system dependency), `serde_json`, and `thiserror`, `a-parser` is designed for high-throughput Tokio services, concurrent data collectors, and memory-safe backend workers orchestrating one or many A-Parser nodes.

## About A-Parser

**[A-Parser](https://a-parser.com/en/)** is a self-hosted, multi-threaded scraping engine shipping with **[110+ built-in scrapers](https://a-parser.com/en/parsers/)** for search engines (Google, Bing, Yandex, DuckDuckGo), e-commerce & social platforms (Amazon, YouTube, TikTok, Instagram), WHOIS/DNS diagnostics, and custom JavaScript/TypeScript scrapers. Pairing Rust's async concurrency with A-Parser's self-hosted worker engine gives engineering teams predictable, flat-cost data pipelines with no per-request cloud markups.

## Installation

Add `a-parser` to your `Cargo.toml`:

```toml
[dependencies]
a-parser = "2"
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Quick Start

```rust
use a_parser::{AParserClient, AuthMode};
use serde_json::json;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = AParserClient::with_options(
        "http://127.0.0.1:9091",
        "YOUR_PASSWORD",
        AuthMode::Body, // Body (default), Bearer, or ApiKey
        Duration::from_secs(120),
    );

    // Health check & runtime metadata
    let ping = client.server_ping().await?;
    println!("ping: {:?}", ping.data);

    // Run a single synchronous parser request
    let res = client
        .requests_run(json!({
            "parser": "SE::Google",
            "preset": "default",
            "query": "a-parser"
        }))
        .await?;
    println!("results: {:?}", res.data);

    // Inspect active tasks
    let tasks = client.tasks_list(json!({ "status": "active", "page": 1 })).await?;
    println!("tasks: {:?}", tasks.data);

    Ok(())
}
```

## Complete API v2 Method Surface

All 11 API v2 domains (56 typed async methods) plus a generic `client.call(action, data)` helper:

- **Server (4):** `server_ping`, `server_info`, `server_update`, `server_restart`
- **Config (3):** `config_get`, `config_update`, `config_update_advanced`
- **Requests (2):** `requests_run`, `requests_batch`
- **ParserTest (3):** `parser_test_start`, `parser_test_get_state`, `parser_test_stop`
- **Templates (3):** `templates_test`, `templates_get_tools`, `templates_set_tools`
- **Tasks (14):** `tasks_list`, `tasks_create`, `tasks_get`, `tasks_get_batch`, `tasks_get_config`, `tasks_update`, `tasks_control`, `tasks_move`, `tasks_clear_completed`, `tasks_get_results`, `tasks_get_results_link`, `tasks_delete_results`, `tasks_list_logged`, `tasks_get_logs`
- **Parsers (8):** `parsers_list`, `parsers_get_info`, `parsers_get_accounts`, `parsers_list_files`, `parsers_read_file`, `parsers_write_file`, `parsers_create`, `parsers_delete`
- **Presets (6):** `presets_list`, `presets_get`, `presets_set`, `presets_delete`, `presets_rename`, `presets_set_category`
- **Proxies (6):** `proxies_list`, `proxies_list_checkers`, `proxies_set_checker_enabled`, `proxies_restart_checker`, `proxies_set_checker_preset`, `proxies_delete_checker_preset`
- **Scheduler (4):** `scheduler_list`, `scheduler_upsert`, `scheduler_set_active`, `scheduler_delete`
- **Files (3):** `files_list`, `files_write_query`, `files_read_result`

## Built-in Proxy Checker & Managed Proxy Pools

A-Parser includes a native **[Proxy Checker](https://a-parser.com/docs/en/guides/proxy-checkers)** with HTTP(S) and SOCKS4/5 support, real-time liveness checks, ban rotation, and preset management — exposed directly through the `proxies_*` methods in this crate.

Alongside your own proxy sources, A-Parser offers dedicated proxy infrastructure:

- **[Unlimited Proxies](https://a-parser.com/en/pages/proxy-unlimited/)** — starting from **$10/week** with unlimited traffic for sustained high-concurrency scraping.
- **[Premium Residential Proxies](https://a-parser.com/en/pages/proxy/)** — **10M+ residential IPs** worldwide from **$0.9/GB** (1 GB trial available).
- **[Premium Mix Proxies](https://a-parser.com/en/pages/proxy-premium-mix/)** — high-volume mixed IP pool from **$0.3/GB** (free trial available).

## A-Parser Editions & Pricing

HTTP JSON API v2 access requires an **A-Parser Enterprise** license (one-time self-hosted license). Full breakdown at **[a-parser.com/en/pages/buy/](https://a-parser.com/en/pages/buy/)**:

| Edition | Regular Price | Highlights |
| --- | --- | --- |
| **Lite** | **$179** | Google & Yandex scrapers, 3 months updates, starter proxy bonus |
| **Pro** | **$299** | All 110+ scrapers, custom JS/TS scrapers & presets, 6 months updates (extra server: **$249**) |
| **Enterprise** | **$479** | Everything in Pro + HTTP JSON API v2, native MCP server, multi-core engine, Redis API (extra server: **$399**) |

Upgrades: **Lite → Pro** `$139`, **Pro → Enterprise** `$199`, **Lite → Enterprise** `$319`. See [License Details](https://a-parser.com/docs/en/a-parser/license).

## Documentation & Links

- [A-Parser Website](https://a-parser.com/en/)
- [A-Parser for Developers](https://a-parser.com/en/a-parser-for-developers/)
- [API v2 Overview](https://a-parser.com/docs/en/api/overview)
- [API v2 Methods Reference](https://a-parser.com/docs/en/api/methods)
- [MCP Server for AI Agents](https://a-parser.com/docs/en/api/mcp)

## License

This crate is licensed under the **MIT License**. Using it with an A-Parser server requires a commercial **A-Parser Enterprise** license.
