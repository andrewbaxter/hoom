use {
    crate::ext,
    serde::{
        Deserialize,
        Serialize,
    },
    std::collections::HashMap,
};

const STORAGE_KEY: &str = "store_v1";

pub async fn load() -> Result<Store, String> {
    let Some(text) = ext::storage_get(STORAGE_KEY).await? else {
        return Ok(Store::default());
    };
    return serde_json::from_str(&text).map_err(|e| format!("Error parsing stored accounts: {}", e));
}

pub async fn save(store: &Store) -> Result<(), String> {
    let text = serde_json::to_string(store).map_err(|e| format!("Error serializing accounts: {}", e))?;
    return ext::storage_set(STORAGE_KEY, &text).await;
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct Store {
    pub accounts: Vec<StoredAccount>,
}

impl Store {
    pub fn find(&self, provider: &str, account: &str) -> Option<usize> {
        return self.accounts.iter().position(|a| a.provider == provider && a.account == account);
    }

    pub fn matching(&self, provider: &str) -> Vec<&StoredAccount> {
        return self.accounts.iter().filter(|a| a.provider == provider).collect();
    }

    pub fn record_use(&mut self, provider: &str, account: &str, rp_origin: &str, now: f64) {
        if let Some(i) = self.find(provider, account) {
            let a = &mut self.accounts[i];
            a.last_used = Some(now);
            a.uses.insert(rp_origin.to_string(), now);
        }
    }

    pub fn remove(&mut self, provider: &str, account: &str) {
        self.accounts.retain(|a| !(a.provider == provider && a.account == account));
    }

    pub fn upsert(&mut self, mut new: StoredAccount) {
        match self.find(&new.provider, &new.account) {
            Some(i) => {
                let old = &self.accounts[i];
                if new.last_used.is_none() {
                    new.last_used = old.last_used;
                }
                if new.uses.is_empty() {
                    new.uses = old.uses.clone();
                }
                self.accounts[i] = new;
            },
            None => {
                self.accounts.push(new);
            },
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StoredAccount {
    pub account: String,
    #[serde(default)]
    pub discovery: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub last_used: Option<f64>,
    #[serde(default)]
    pub name: Option<String>,
    pub provider: String,
    #[serde(default)]
    pub uses: HashMap<String, f64>,
}

impl StoredAccount {
    pub fn display_name(&self) -> String {
        return self.name.clone().unwrap_or_else(|| self.account.clone());
    }
}
