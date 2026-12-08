//! Cloudflare Web Analytics beacon for Laravel for Rust, configured from the database.
//!
//! [`CloudflareWebAnalyticsSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `cloudflare_web_analytics` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `cloudflare_web_analytics` settings group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudflareWebAnalyticsSettings {
    /// Cloudflare Web Analytics token (32 hex chars). Anything else = no script.
    pub token: Option<String>,
}

impl Settings for CloudflareWebAnalyticsSettings {
    const GROUP: &'static str = "cloudflare_web_analytics";
}

impl CloudflareWebAnalyticsSettings {
    /// Whether the token is 32 hex characters.
    #[must_use]
    pub fn is_configured(&self) -> bool {
        self.token
            .as_deref()
            .is_some_and(|token| token.len() == 32 && token.chars().all(|c| c.is_ascii_hexdigit()))
    }
}

/// The beacon `<script>`, or `""` without a valid token.
#[must_use]
pub fn script(settings: &CloudflareWebAnalyticsSettings, nonce: Option<&str>) -> String {
    match settings
        .token
        .as_deref()
        .filter(|_| settings.is_configured())
    {
        Some(token) => format!(
            r#"<script{} defer src="https://static.cloudflareinsights.com/beacon.min.js" data-cf-beacon='{{"token":"{token}"}}'></script>"#,
            nonce_attribute(nonce)
        ),
        None => String::new(),
    }
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<CloudflareWebAnalyticsSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
