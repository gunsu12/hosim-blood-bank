use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view;

pub fn build_content_security_policy(nonce: &str, is_local: bool, is_secure: bool) -> String {
    if is_local {
        return format!(
            "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'self'; form-action 'self'; script-src 'self' 'nonce-{nonce}' http://localhost:* http://127.0.0.1:* http://[::1]:*; style-src 'self' 'unsafe-inline' https://fonts.bunny.net http://localhost:* http://127.0.0.1:* http://[::1]:*; font-src 'self' https://fonts.bunny.net data:; img-src 'self' data: blob: http://localhost:* http://127.0.0.1:* http://[::1]:*; connect-src 'self' http://localhost:* http://127.0.0.1:* http://[::1]:* ws://localhost:* ws://127.0.0.1:* ws://[::1]:*"
        );
    }

    let mut policy = format!(
        "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'self'; form-action 'self'; script-src 'self' 'nonce-{nonce}'; style-src 'self' 'unsafe-inline' https://fonts.bunny.net; font-src 'self' https://fonts.bunny.net data:; img-src 'self' data: blob:; connect-src 'self'"
    );

    if is_secure {
        policy.push_str("; upgrade-insecure-requests");
    }

    policy
}

fn set_default_header(response: Response, name: &'static str, value: impl AsRef<str>) -> Response {
    if response.headers().contains_key(name) {
        return response;
    }

    response.with_header(name, value.as_ref())
}

#[middleware]
pub async fn add_security_headers(request: Request, next: Next) -> Response {
    let nonce = laravel::str::random(32);
    view::use_csp_nonce(&nonce);

    let is_secure = request.is_secure();
    let is_local = laravel::config().app.env.is_local();

    let mut response = next.run(request).await;

    response = set_default_header(response, "referrer-policy", "strict-origin-when-cross-origin");
    response = set_default_header(
        response,
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), payment=(), usb=()",
    );
    response = set_default_header(response, "cross-origin-opener-policy", "same-origin");
    response = set_default_header(
        response,
        "content-security-policy",
        build_content_security_policy(&nonce, is_local, is_secure),
    );

    if is_secure && !is_local {
        response = set_default_header(
            response,
            "strict-transport-security",
            "max-age=31536000; includeSubDomains",
        );
    }

    response
}
