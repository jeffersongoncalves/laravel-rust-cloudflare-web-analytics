use laravel_rust_cloudflare_web_analytics::{CloudflareWebAnalyticsSettings, script};

fn settings(token: &str) -> CloudflareWebAnalyticsSettings {
    CloudflareWebAnalyticsSettings {
        token: Some(token.into()),
    }
}

#[test]
fn renders_the_beacon_for_a_valid_token() {
    let token = "0123456789abcdef0123456789ABCDEF";
    assert_eq!(
        script(&settings(token), Some("n")),
        format!(
            r#"<script nonce="n" defer src="https://static.cloudflareinsights.com/beacon.min.js" data-cf-beacon='{{"token":"{token}"}}'></script>"#
        )
    );
}

#[test]
fn renders_nothing_without_a_valid_token() {
    assert_eq!(script(&CloudflareWebAnalyticsSettings::default(), None), "");
    assert_eq!(script(&settings("abc"), None), "");
    assert_eq!(
        script(&settings("0123456789abcdef0123456789abcdeg"), None),
        ""
    );
}
