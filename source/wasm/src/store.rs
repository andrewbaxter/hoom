use {
    hoom_wasm::ext,
    js_sys::Reflect,
    serde::{
        Deserialize,
        Serialize,
    },
    std::collections::HashMap,
    wasm_bindgen::JsValue,
};

const STORAGE_KEY: &str = "store_v2";

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ContainerUsage {
    pub last_used_ms: f64,
    #[serde(default)]
    pub last_used_ms_by_rp_origin: HashMap<String, f64>,
}

pub async fn load() -> Result<Store, String> {
    let res = ext::browser_call(&["storage", "local", "get"], &[JsValue::from(STORAGE_KEY)]).await?;
    let Some(text) =
        Reflect::get(&res, &JsValue::from(STORAGE_KEY))
            .map_err(|e| ext::js_err("Error reading storage result", e))?
            .as_string() else {
            return Ok(Store::default());
        };
    return serde_json::from_str(&text).map_err(|e| format!("Error parsing stored provider accounts: {}", e));
}

pub async fn save(store: &Store) -> Result<(), String> {
    let text = serde_json::to_string(store).map_err(|e| format!("Error serializing provider accounts: {}", e))?;
    let o = js_sys::Object::new();
    Reflect::set(&o, &JsValue::from(STORAGE_KEY), &JsValue::from(text)).unwrap();
    ext::browser_call(&["storage", "local", "set"], &[o.into()]).await?;
    return Ok(());
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct Store {
    pub provider_accounts: Vec<StoredProviderAccount>,
    #[serde(default)]
    pub registration_disabled: bool,
}

impl Store {
    pub fn find(&self, provider_origin: &str, account_id: &str) -> Option<usize> {
        return self
            .provider_accounts
            .iter()
            .position(|a| a.provider_origin == provider_origin && a.account_id == account_id);
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StoredProviderAccount {
    pub account_id: String,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub icon_data_url: Option<String>,
    #[serde(default)]
    pub oidc_discovery_url: Option<String>,
    pub provider_origin: String,
    #[serde(default)]
    pub usage_by_container_id: HashMap<String, ContainerUsage>,
}

impl StoredProviderAccount {
    pub fn label(&self) -> String {
        if let Some(n) = &self.display_name {
            return n.clone();
        }
        if !self.account_id.is_empty() {
            return self.account_id.clone();
        }
        return self.provider_origin.clone();
    }
}
