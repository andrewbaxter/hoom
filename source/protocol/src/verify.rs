#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceptance() {
        let listed = vec!["https://idp.example".to_string(), "https://accounts.google.com".to_string()];
        assert!(provider_accepted(&listed, false, "https://idp.example", false));
        assert!(provider_accepted(&listed, false, "https://accounts.google.com", false));
        assert!(!provider_accepted(&listed, false, "https://other.example", true));
        assert!(provider_accepted(&listed, true, "https://other.example", true));
        assert!(!provider_accepted(&listed, true, "https://other.example", false));
        assert!(provider_accepted(&listed, true, "https://accounts.google.com", false));
        assert!(!provider_accepted(&listed, true, "https://github.com", false));
        assert!(provider_accepted(&[], true, "https://self-hosted.example", true));
        assert!(!provider_accepted(&[], true, "https://self-hosted.example", false));
        assert!(!provider_accepted(&[], false, "https://self-hosted.example", true));
    }

    #[test]
    fn initiate_login() {
        assert_eq!(
            initiate_login_url(
                "https://rp.example/login",
                "/oidc/initiate",
                "https://idp.example",
                "alice@example.com"
            ).unwrap(),
            "https://rp.example/oidc/initiate?iss=https%3A%2F%2Fidp.example&login_hint=alice%40example.com"
        );
        assert_eq!(
            initiate_login_url("https://rp.example/a/b", "initiate?x=1", "https://idp.example/tenant", "").unwrap(),
            "https://rp.example/a/initiate?x=1&iss=https%3A%2F%2Fidp.example%2Ftenant"
        );
        assert_eq!(
            initiate_login_url(
                "https://rp.example/",
                "https://rp.example/initiate?iss=https%3A%2F%2Fevil.example&login_hint=bob",
                "https://idp.example",
                "alice",
            ).unwrap(),
            "https://rp.example/initiate?iss=https%3A%2F%2Fidp.example&login_hint=alice"
        );
        assert!(
            initiate_login_url(
                "https://rp.example/",
                "https://evil.example/initiate",
                "https://idp.example",
                ""
            ).is_err()
        );
        assert!(
            initiate_login_url("https://rp.example/", "//evil.example/initiate", "https://idp.example", "").is_err()
        );
        assert!(
            initiate_login_url("https://rp.example/", "http://rp.example/initiate", "https://idp.example", "").is_err()
        );
    }

    #[test]
    fn issuer_bad() {
        assert!(issuer("http://example.com").is_err());
        assert!(issuer("https://example.com/?x=1").is_err());
        assert!(issuer("https://example.com/#frag").is_err());
        assert!(issuer("ftp://example.com").is_err());
        assert!(issuer("javascript:alert(1)").is_err());
        assert!(issuer("example.com").is_err());
        assert!(issuer("").is_err());
    }

    #[test]
    fn issuer_ok() {
        assert_eq!(issuer("https://accounts.example.com").unwrap(), "https://accounts.example.com");
        assert_eq!(issuer("https://accounts.example.com/").unwrap(), "https://accounts.example.com/");
        assert_eq!(issuer("https://idp.example/realms/main").unwrap(), "https://idp.example/realms/main");
        assert_eq!(issuer("https://x.example:8443").unwrap(), "https://x.example:8443");
        assert_eq!(issuer("http://localhost:8081").unwrap(), "http://localhost:8081");
        assert_eq!(issuer("http://127.0.0.1:8081").unwrap(), "http://127.0.0.1:8081");
    }

    #[test]
    fn secure_origin_ok() {
        assert_eq!(secure_origin("https://rp.example/some/page?x=1#y").unwrap(), "https://rp.example");
        assert_eq!(secure_origin("https://Rp.Example:443/").unwrap(), "https://rp.example");
        assert_eq!(secure_origin("http://localhost:8081/x").unwrap(), "http://localhost:8081");
        assert!(secure_origin("http://rp.example/").is_err());
        assert!(secure_origin("file:///tmp/x.html").is_err());
        assert!(secure_origin("about:blank").is_err());
    }
}

use url::{
    Host,
    Url,
};

pub fn initiate_login_url(
    page_url: &str,
    initiate_login_uri: &str,
    issuer: &str,
    login_hint: &str,
) -> Result<String, String> {
    let page = Url::parse(page_url).map_err(|e| format!("Invalid page URL [{}]: {}", page_url, e))?;
    let mut url =
        page.join(initiate_login_uri).map_err(|e| format!("Invalid URL [{}]: {}", initiate_login_uri, e))?;
    if url.origin() != page.origin() {
        return Err(
            format!(
                "Login initiation endpoint [{}] must be on the same origin as the page [{}]",
                url,
                page.origin().ascii_serialization()
            ),
        );
    }
    let pairs: Vec<(String, String)> =
        url
            .query_pairs()
            .filter(|(k, _)| k != "iss" && k != "login_hint")
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
    {
        let mut q = url.query_pairs_mut();
        q.clear();
        for (k, v) in &pairs {
            q.append_pair(k, v);
        }
        q.append_pair("iss", issuer);
        if !login_hint.is_empty() {
            q.append_pair("login_hint", login_hint);
        }
    }
    return Ok(url.to_string());
}

pub fn issuer(listed: &str) -> Result<String, String> {
    let url = Url::parse(listed).map_err(|e| format!("Invalid issuer [{}]: {}", listed, e))?;
    if url.query().is_some() || url.fragment().is_some() {
        return Err(format!("Issuer [{}] must not have a query or fragment", listed));
    }
    if !scheme_allowed(&url) {
        return Err(format!("Issuer [{}] must be https (or http on localhost)", listed));
    }
    return Ok(listed.to_string());
}

pub fn provider_accepted(
    listed_issuers: &[String],
    open: bool,
    issuer: &str,
    provider_open_registration_supported: bool,
) -> bool {
    if listed_issuers.iter().any(|p| p == issuer) {
        return true;
    }
    return open && provider_open_registration_supported;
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
    if !scheme_allowed(&url) {
        return Err(format!("Only https (or http on localhost) is allowed, got [{}]", url));
    }
    let origin = url.origin();
    if !origin.is_tuple() {
        return Err(format!("URL [{}] has an opaque origin", url));
    }
    return Ok(origin.ascii_serialization());
}
