use app::http::middleware::build_content_security_policy;
use laravel::testing::prelude::*;

#[laravel::test]
async fn web_api_and_404_responses_include_security_headers_with_unique_nonces(
    app: Application,
) -> laravel::Result<()> {
    let first_home = app.get("/").await;
    first_home
        .assert_ok()
        .assert_header("x-frame-options", "SAMEORIGIN")
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("referrer-policy", "strict-origin-when-cross-origin")
        .assert_header(
            "permissions-policy",
            "camera=(), microphone=(), geolocation=(), payment=(), usb=()",
        )
        .assert_header("cross-origin-opener-policy", "same-origin")
        .assert_header_contains("content-security-policy", "default-src 'self'")
        .assert_header_contains("content-security-policy", "object-src 'none'")
        .assert_header_contains("content-security-policy", "frame-ancestors 'self'")
        .assert_header_contains("content-security-policy", "base-uri 'self'")
        .assert_header_contains("content-security-policy", "form-action 'self'")
        .assert_header_contains("content-security-policy", "https://fonts.bunny.net")
        .assert_header_contains("content-security-policy", "'nonce-")
        .assert_header_missing("strict-transport-security");

    let first_csp = first_home
        .header("content-security-policy")
        .expect("content-security-policy header on first response")
        .to_owned();

    let second_login = app.get("/login").await;
    second_login
        .assert_ok()
        .assert_header("x-frame-options", "SAMEORIGIN")
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("referrer-policy", "strict-origin-when-cross-origin")
        .assert_header_missing("strict-transport-security");

    let second_csp = second_login
        .header("content-security-policy")
        .expect("content-security-policy header on second response");
    assert_ne!(first_csp, second_csp);

    app.get("/api/version")
        .await
        .assert_ok()
        .assert_header("x-frame-options", "SAMEORIGIN")
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("referrer-policy", "strict-origin-when-cross-origin")
        .assert_header_present("permissions-policy")
        .assert_header("cross-origin-opener-policy", "same-origin")
        .assert_header_present("content-security-policy");

    app.get("/does-not-exist")
        .await
        .assert_not_found()
        .assert_header("x-frame-options", "SAMEORIGIN")
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("referrer-policy", "strict-origin-when-cross-origin")
        .assert_header_present("permissions-policy")
        .assert_header("cross-origin-opener-policy", "same-origin")
        .assert_header_present("content-security-policy");

    Ok(())
}

#[laravel::test]
async fn https_requests_receive_hsts_and_upgrade_insecure_requests(app: Application) -> laravel::Result<()> {
    app.get("https://localhost/")
        .await
        .assert_ok()
        .assert_header("strict-transport-security", "max-age=31536000; includeSubDomains")
        .assert_header_contains("content-security-policy", "upgrade-insecure-requests");

    Ok(())
}

#[test]
fn csp_policy_adapts_to_local_and_production_environments() {
    let local_csp = build_content_security_policy("abc123", true, false);
    assert!(local_csp.contains("script-src 'self' 'nonce-abc123' http://localhost:*"));
    assert!(local_csp.contains("ws://localhost:*"));
    assert!(!local_csp.contains("upgrade-insecure-requests"));

    let prod_https_csp = build_content_security_policy("abc123", false, true);
    assert!(prod_https_csp.contains("script-src 'self' 'nonce-abc123';"));
    assert!(!prod_https_csp.contains("http://localhost:*"));
    assert!(!prod_https_csp.contains("ws://localhost:*"));
    assert!(prod_https_csp.contains("upgrade-insecure-requests"));
}
