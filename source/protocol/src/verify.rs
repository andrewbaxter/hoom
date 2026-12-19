#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceptance() {
        let listed = vec!["https://idp.example".to_string(), "https://accounts.google.com".to_string()];
        assert!(provider_accepted(&listed, false, "https://idp.example", false));
        assert!(provider_accepted(&listed, false, "https://accounts.google.com", true));
        assert!(!provider_accepted(&listed, false, "https://other.example", false));
        assert!(provider_accepted(&listed, true, "https://other.example", false));
        assert!(provider_accepted(&listed, true, "https://accounts.google.com", true));
        assert!(!provider_accepted(&listed, true, "https://github.com", true));
        assert!(provider_accepted(&[], true, "https://self-hosted.example", false));
        assert!(!provider_accepted(&[], false, "https://self-hosted.example", false));
    }

    #[test]
    fn authorization_url_match() {
        let endpoint = "https://accounts.example.com/o/oauth2/v2/auth";
        check_authorization_url(
            "https://accounts.example.com/o/oauth2/v2/auth?client_id=x&state=y&nonce=z&redirect_uri=https%3A%2F%2Frp.example%2Fcb",
            endpoint,
        ).unwrap();
        check_authorization_url("https://accounts.example.com/o/oauth2/v2/auth", endpoint).unwrap();
        check_authorization_url(
            "http://localhost:8081/authorize?state=1",
            "http://localhost:8081/authorize",
        ).unwrap();
    }

    #[test]
    fn authorization_url_mismatch() {
        let endpoint = "https://accounts.example.com/authorize";
        assert!(check_authorization_url("https://accounts.example.com.evil.example/authorize", endpoint).is_err());
        assert!(check_authorization_url("https://accounts-example.com/authorize", endpoint).is_err());
        assert!(check_authorization_url("https://accounts.example.com@evil.example/authorize", endpoint).is_err());
        assert!(check_authorization_url("https://accounts.example.com/authorize/../phish", endpoint).is_err());
        assert!(check_authorization_url("https://accounts.example.com/phish", endpoint).is_err());
        assert!(check_authorization_url("https://accounts.example.com/authorize/", endpoint).is_err());
        assert!(check_authorization_url("http://accounts.example.com/authorize", endpoint).is_err());
        assert!(check_authorization_url("javascript:alert(1)", endpoint).is_err());
        assert!(check_authorization_url("data:text/html,hi", endpoint).is_err());
        assert!(check_authorization_url("", endpoint).is_err());
        assert!(check_authorization_url("https://accounts.example.com/authorize", "").is_err());
    }

    #[test]
    fn login_hint() {
        assert_eq!(
            with_login_hint("https://idp.example/auth?client_id=x&state=s", "alice@example.com").unwrap(),
            "https://idp.example/auth?client_id=x&state=s&login_hint=alice%40example.com"
        );
        assert_eq!(
            with_login_hint("https://idp.example/auth?login_hint=bob&state=s", "alice").unwrap(),
            "https://idp.example/auth?state=s&login_hint=alice"
        );
        assert_eq!(
            with_login_hint("https://idp.example/auth", "a b").unwrap(),
            "https://idp.example/auth?login_hint=a+b"
        );
        assert_eq!(
            with_login_hint("https://idp.example/auth?login_hint=bob&state=s", "").unwrap(),
            "https://idp.example/auth?state=s"
        );
        let hinted = with_login_hint("https://idp.example/auth?x=1", "alice").unwrap();
        check_authorization_url(&hinted, "https://idp.example/auth").unwrap();
    }

    #[test]
    fn provider_origin_bad() {
        assert!(provider_origin("http://example.com").is_err());
        assert!(provider_origin("https://example.com/login").is_err());
        assert!(provider_origin("https://example.com/?x=1").is_err());
        assert!(provider_origin("https://example.com/#frag").is_err());
        assert!(provider_origin("ftp://example.com").is_err());
        assert!(provider_origin("javascript:alert(1)").is_err());
        assert!(provider_origin("example.com").is_err());
        assert!(provider_origin("").is_err());
    }

    #[test]
    fn provider_origin_ok() {
        assert_eq!(provider_origin("https://accounts.example.com").unwrap(), "https://accounts.example.com");
        assert_eq!(provider_origin("https://accounts.example.com/").unwrap(), "https://accounts.example.com");
        assert_eq!(provider_origin("https://Accounts.Example.com:443/").unwrap(), "https://accounts.example.com");
        assert_eq!(provider_origin("https://x.example:8443").unwrap(), "https://x.example:8443");
        assert_eq!(provider_origin("http://localhost:8081").unwrap(), "http://localhost:8081");
        assert_eq!(provider_origin("http://127.0.0.1:8081").unwrap(), "http://127.0.0.1:8081");
    }

    #[test]
    fn provider_url_check() {
        assert_eq!(
            provider_url(
                "https://login.microsoftonline.com",
                "https://login.microsoftonline.com/common/v2.0/.well-known/openid-configuration",
            ).unwrap(),
            "https://login.microsoftonline.com/common/v2.0/.well-known/openid-configuration"
        );
        assert!(provider_url("https://github.com", "https://github.com/login/oauth/authorize").is_ok());
        assert!(provider_url("https://github.com", "https://evil.example/login/oauth/authorize").is_err());
        assert!(provider_url("https://github.com", "http://github.com/login/oauth/authorize").is_err());
        assert!(provider_url("https://github.com", "/login/oauth/authorize").is_err());
    }

    #[test]
    fn same_origin_resolution() {
        assert_eq!(
            resolve_same_origin("https://rp.example/login", "/auth/hoom/start").unwrap(),
            "https://rp.example/auth/hoom/start"
        );
        assert_eq!(resolve_same_origin("https://rp.example/a/b", "start").unwrap(), "https://rp.example/a/start");
        assert_eq!(
            resolve_same_origin("https://rp.example/", "https://rp.example/start").unwrap(),
            "https://rp.example/start"
        );
        assert!(resolve_same_origin("https://rp.example/", "https://evil.example/start").is_err());
        assert!(resolve_same_origin("https://rp.example/", "//evil.example/start").is_err());
        assert!(resolve_same_origin("https://rp.example/", "http://rp.example/start").is_err());
    }

    #[test]
    fn secure_origin_ok() {
        assert_eq!(secure_origin("https://rp.example/some/page?x=1#y").unwrap(), "https://rp.example");
        assert!(secure_origin("http://rp.example/").is_err());
        assert!(secure_origin("file:///tmp/x.html").is_err());
        assert!(secure_origin("about:blank").is_err());
    }
}

use url::{
    Host,
    Url,
};

pub fn check_authorization_url(authorization_url: &str, authorization_endpoint: &str) -> Result<(), String> {
    let auth =
        Url::parse(
            authorization_url,
        ).map_err(|e| format!("Invalid authorization URL [{}]: {}", authorization_url, e))?;
    let endpoint =
        Url::parse(
            authorization_endpoint,
        ).map_err(|e| format!("Invalid authorization endpoint [{}]: {}", authorization_endpoint, e))?;
    if !scheme_allowed(&auth) {
        return Err(format!("Refusing to navigate: authorization URL [{}] is not https", authorization_url));
    }
    if auth.origin() != endpoint.origin() || auth.path() != endpoint.path() {
        return Err(
            format!(
                "Refusing to navigate: authorization URL [{}] does not match provider's authorization endpoint [{}]",
                authorization_url,
                authorization_endpoint
            ),
        );
    }
    return Ok(());
}

fn origin_of(url: &Url) -> Result<String, String> {
    if !scheme_allowed(url) {
        return Err(format!("Only https origins (or http on localhost) are allowed, got [{}]", url));
    }
    let origin = url.origin();
    if !origin.is_tuple() {
        return Err(format!("URL [{}] has an opaque origin", url));
    }
    return Ok(origin.ascii_serialization());
}

pub fn provider_accepted(
    listed_provider_origins: &[String],
    open: bool,
    provider_origin: &str,
    is_known_provider: bool,
) -> bool {
    if listed_provider_origins.iter().any(|p| p == provider_origin) {
        return true;
    }
    return open && !is_known_provider;
}

pub fn provider_origin(listed: &str) -> Result<String, String> {
    let url = Url::parse(listed).map_err(|e| format!("Invalid provider origin [{}]: {}", listed, e))?;
    if url.path() != "/" || url.query().is_some() || url.fragment().is_some() {
        return Err(format!("Provider origin [{}] must be a bare origin, with no path, query or fragment", listed));
    }
    let origin = origin_of(&url)?;
    return Ok(origin);
}

pub fn provider_url(provider_origin: &str, url: &str) -> Result<String, String> {
    let parsed = Url::parse(url).map_err(|e| format!("Invalid URL [{}]: {}", url, e))?;
    if origin_of(&parsed)? != provider_origin {
        return Err(format!("URL [{}] is not on the provider origin [{}]", url, provider_origin));
    }
    return Ok(parsed.to_string());
}

pub fn resolve_same_origin(page_url: &str, relative: &str) -> Result<String, String> {
    let page = Url::parse(page_url).map_err(|e| format!("Invalid page URL [{}]: {}", page_url, e))?;
    let resolved = page.join(relative).map_err(|e| format!("Invalid URL [{}]: {}", relative, e))?;
    if resolved.origin() != page.origin() {
        return Err(
            format!(
                "Start endpoint [{}] must be on the same origin as the page [{}]",
                resolved,
                page.origin().ascii_serialization()
            ),
        );
    }
    return Ok(resolved.to_string());
}

fn scheme_allowed(url: &Url) -> bool {
    match url.scheme() {
        "https" => return true,
        "http" => {
            match url.host() {
                Some(Host::Domain("localhost")) => return true,
                Some(Host::Ipv4(a)) if a.is_loopback() => return true,
                Some(Host::Ipv6(a)) if a.is_loopback() => return true,
                _ => return false,
            }
        },
        _ => return false,
    }
}

pub fn secure_origin(url: &str) -> Result<String, String> {
    let url = Url::parse(url).map_err(|e| format!("Invalid URL [{}]: {}", url, e))?;
    return origin_of(&url);
}

pub fn with_login_hint(authorization_url: &str, account_id: &str) -> Result<String, String> {
    let mut url =
        Url::parse(
            authorization_url,
        ).map_err(|e| format!("Invalid authorization URL [{}]: {}", authorization_url, e))?;
    let pairs: Vec<(String, String)> =
        url
            .query_pairs()
            .filter(|(k, _)| k != "login_hint")
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
    {
        let mut q = url.query_pairs_mut();
        q.clear();
        for (k, v) in &pairs {
            q.append_pair(k, v);
        }
        if !account_id.is_empty() {
            q.append_pair("login_hint", account_id);
        }
    }
    return Ok(url.to_string());
}
