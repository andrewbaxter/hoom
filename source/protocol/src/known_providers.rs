#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_valid() {
        assert!(!all().is_empty());
        let mut ids = std::collections::HashSet::new();
        for p in all() {
            assert!(p.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{}", p.id);
            assert!(ids.insert(p.id.clone()), "duplicate id {}", p.id);
            assert_eq!(crate::verify::issuer(&p.issuer).unwrap(), p.issuer);
            let issuer_origin = crate::verify::secure_origin(&p.issuer).unwrap();
            match &p.protocol {
                KnownProviderProtocol::Oidc(KnownProviderOidc { oidc_discovery_urls }) => {
                    for d in oidc_discovery_urls {
                        assert_eq!(crate::verify::secure_origin(d).unwrap(), issuer_origin, "{}", d);
                    }
                },
                KnownProviderProtocol::Oauth2(KnownProviderOauth2 { authorization_endpoint }) => {
                    assert_eq!(crate::verify::secure_origin(authorization_endpoint).unwrap(), issuer_origin);
                },
            }
            for o in &p.page_origins {
                assert_eq!(crate::verify::secure_origin(o).unwrap(), *o);
            }
        }
    }
}

use {
    serde::{
        Deserialize,
        Serialize,
    },
    std::sync::OnceLock,
};

pub fn all() -> &'static [KnownProvider] {
    static TABLE: OnceLock<Vec<KnownProvider>> = OnceLock::new();
    return TABLE.get_or_init(|| {
        return serde_json::from_str(
            include_str!("../known_providers.json"),
        ).expect("known_providers.json is malformed");
    });
}

pub fn for_page_origin(page_origin: &str) -> Option<&'static KnownProvider> {
    return all()
        .iter()
        .find(
            |p| crate::verify::secure_origin(&p.issuer).ok().as_deref() == Some(page_origin) ||
                p.page_origins.iter().any(|o| o == page_origin),
        );
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct KnownProvider {
    #[serde(default)]
    pub account_id_meta_name: Option<String>,
    pub display_name: String,
    pub id: String,
    pub issuer: String,
    #[serde(default)]
    pub page_origins: Vec<String>,
    pub protocol: KnownProviderProtocol,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct KnownProviderOauth2 {
    pub authorization_endpoint: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct KnownProviderOidc {
    #[serde(default)]
    pub oidc_discovery_urls: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
pub enum KnownProviderProtocol {
    Oauth2(KnownProviderOauth2),
    Oidc(KnownProviderOidc),
}
