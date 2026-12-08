![Laravel Rust Cloudflare Web Analytics](banners/laravel-rust-cloudflare-web-analytics.png)

# Laravel Rust Cloudflare Web Analytics

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-cloudflare-web-analytics?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-cloudflare-web-analytics/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-cloudflare-web-analytics/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-cloudflare-web-analytics/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-cloudflare-web-analytics?style=flat-square)](LICENSE.md)

[Cloudflare Web Analytics beacon](https://www.cloudflare.com/web-analytics/) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-cloudflare-web-analytics](https://github.com/jeffersongoncalves/laravel-cloudflare-web-analytics). The settings live in the same `settings` rows (group `cloudflare_web_analytics`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-cloudflare-web-analytics = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_cloudflare_web_analytics::CloudflareWebAnalyticsSettings;

laravel_rust_settings::save(&CloudflareWebAnalyticsSettings {
    token: Some("0123456789abcdef0123456789abcdef".into()),
})
.await?;

// in your layout's <head>; "" without a valid token
let beacon = laravel_rust_cloudflare_web_analytics::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `token` | `None` | Web Analytics token (32 hex characters). Anything else renders nothing. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
