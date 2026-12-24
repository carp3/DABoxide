//! Decides who may use the server.
//!
//! Even a server that only this computer can reach is exposed to every web page open in
//! its browser, so requests that such pages could cause are refused:
//!
//! * The `Host` must be a local name or an address. This stops pages that point their own
//!   domain name at this computer.
//! * Requests made by other websites are refused, except for following a link to the page.

use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::collections::VecDeque;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};
use subtle::ConstantTimeEq;

const COOKIE: &str = "daboxide";
/// Browsers that stay signed in at the same time.
const SESSIONS: usize = 100;

/// Endings of names that only exist in local networks.
const LOCAL: [&str; 7] = [
    ".local",
    ".localhost",
    ".lan",
    ".home",
    ".internal",
    ".home.arpa",
    ".fritz.box",
];

pub struct Guard {
    password: String,
    host: Option<String>,
    sessions: Mutex<VecDeque<String>>,
}

impl Guard {
    pub fn new(password: &str, host: Option<&str>) -> Self {
        Self {
            password: password.into(),
            host: host.map(str::to_lowercase),
            sessions: Mutex::default(),
        }
    }

    fn allows_host(&self, host: &str) -> bool {
        let name = host_name(host).to_lowercase();
        let bare = name.trim_start_matches('[').trim_end_matches(']');
        bare.parse::<IpAddr>().is_ok()
            || !name.is_empty() && !name.contains('.')
            || LOCAL.iter().any(|end| name.ends_with(end))
            || self.host.as_ref() == Some(&name)
    }

    /// Checks a password, and returns the cookie of a new session.
    pub fn sign_in(&self, password: &str) -> Option<String> {
        if !bool::from(password.as_bytes().ct_eq(self.password.as_bytes())) {
            return None;
        }
        let mut random = [0; 24];
        getrandom::fill(&mut random).ok()?;
        let token: String = random.iter().map(|b| format!("{b:02x}")).collect();
        let cookie =
            format!("{COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age=31536000");
        let mut sessions = self.sessions.lock().unwrap_or_else(PoisonError::into_inner);
        if sessions.len() == SESSIONS {
            sessions.pop_front();
        }
        sessions.push_back(token);
        Some(cookie)
    }

    pub fn signed_in(&self, headers: &HeaderMap) -> bool {
        if self.password.is_empty() {
            return true;
        }
        let sessions = self.sessions.lock().unwrap_or_else(PoisonError::into_inner);
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';'))
            .filter_map(|c| c.trim().split_once('='))
            .any(|(name, token)| {
                name == COOKIE
                    && sessions
                        .iter()
                        .any(|s| bool::from(s.as_bytes().ct_eq(token.as_bytes())))
            })
    }
}

/// A host without its port.
fn host_name(host: &str) -> &str {
    match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    }
}

/// Checks every request before it is handled.
pub async fn check(State(guard): State<Arc<Guard>>, request: Request, next: Next) -> Response {
    let headers = request.headers();
    let text = |name: header::HeaderName| headers.get(name).and_then(|v| v.to_str().ok());
    let host = text(header::HOST).unwrap_or_default();
    if !guard.allows_host(host) {
        return (StatusCode::MISDIRECTED_REQUEST, "Unknown host name").into_response();
    }
    let path = request.uri().path();
    let site = text(header::HeaderName::from_static("sec-fetch-site"));
    let foreign = matches!(site, Some("cross-site" | "same-site"))
        || text(header::ORIGIN).is_some_and(|o| {
            o.strip_prefix("http://")
                .or_else(|| o.strip_prefix("https://"))
                != Some(host)
        });
    let link = path == "/" && request.method() == Method::GET;
    if foreign && !link {
        return StatusCode::FORBIDDEN.into_response();
    }
    let open = !path.starts_with("/api/") || matches!(path, "/api/sign-in" | "/api/texts");
    if !open && !guard.signed_in(headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    for (name, value) in [
        (
            "content-security-policy",
            "default-src 'self'; frame-ancestors 'none'; base-uri 'none'",
        ),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        ("cross-origin-resource-policy", "same-origin"),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    headers
        .entry(header::CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-cache"));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_local_names_are_allowed() {
        let guard = Guard::new("", Some("Radio.example.org"));
        for good in [
            "localhost:8642",
            "127.0.0.1:8642",
            "[::1]:8642",
            "192.168.1.5",
            "my-mac.local:8642",
            "server",
            "pc.fritz.box",
            "radio.example.org",
        ] {
            assert!(guard.allows_host(good), "{good}");
        }
        for bad in [
            "",
            "evil.example",
            "localhost.evil.example:8642",
            "127.0.0.1.evil.example",
        ] {
            assert!(!guard.allows_host(bad), "{bad}");
        }
    }

    #[test]
    fn sessions_need_the_password() {
        let guard = Guard::new("secret", None);
        assert!(guard.sign_in("wrong").is_none());
        let cookie = guard.sign_in("secret").unwrap();
        let mut headers = HeaderMap::new();
        assert!(!guard.signed_in(&headers));
        headers.insert(
            header::COOKIE,
            cookie.split(';').next().unwrap().parse().unwrap(),
        );
        assert!(guard.signed_in(&headers));
        headers.insert(header::COOKIE, "daboxide=1234".parse().unwrap());
        assert!(!guard.signed_in(&headers));
    }
}
