#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_valid() {
        assert!(!all().is_empty());
        for p in all() {
            assert_eq!(crate::verify::provider_origin(&p.origin).unwrap(), p.origin);
            for d in &p.discovery {
                crate::verify::provider_url(&p.origin, d).unwrap();
            }
            if let Some(e) = &p.authorization_endpoint {
                crate::verify::provider_url(&p.origin, e).unwrap();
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

pub const KNOWN_PROVIDERS_JSON: &str = include_str!("../known_providers.json");

pub fn all() -> &'static [KnownProvider] {
    static TABLE: OnceLock<Vec<KnownProvider>> = OnceLock::new();
    return TABLE.get_or_init(|| {
        return serde_json::from_str(KNOWN_PROVIDERS_JSON).expect("known_providers.json is malformed");
    });
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct KnownProvider {
    pub account_hint: String,
    #[serde(default)]
    pub authorization_endpoint: Option<String>,
    #[serde(default)]
    pub discovery: Vec<String>,
    pub name: String,
    pub origin: String,
    #[serde(default)]
    pub prefill_meta: Option<String>,
}

pub fn lookup(origin: &str) -> Option<&'static KnownProvider> {
    return all().iter().find(|p| p.origin == origin);
}
