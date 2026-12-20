use {
    hoom_protocol::{
        ipc::{
            PageKind,
            StartLogin,
            background_ipc,
        },
        verify,
    },
    hoom_wasm::{
        ext,
        msg,
        store,
    },
    js_sys::Reflect,
    serde::{
        Deserialize,
        Serialize,
    },
    wasm_bindgen::{
        JsValue,
        prelude::wasm_bindgen,
    },
};

const POLICING_PREFIX: &str = "policing:";

async fn end_policing(tab_id: f64) -> Result<Option<Policing>, String> {
    let Some(policing) = load_policing(tab_id).await? else {
        return Ok(None);
    };
    let key = policing_key(tab_id);
    ext::browser_call(&["declarativeNetRequest", "updateSessionRules"], &[ext::to_js(&serde_json::json!({
        "removeRuleIds": policing.rule_ids
    }))?]).await?;
    ext::browser_call(&["storage", "session", "remove"], &[JsValue::from(&key)]).await?;
    ext::browser_call(&["alarms", "clear"], &[JsValue::from(&key)]).await?;
    return Ok(Some(policing));
}

async fn load_policing(tab_id: f64) -> Result<Option<Policing>, String> {
    let key = policing_key(tab_id);
    let res = ext::browser_call(&["storage", "session", "get"], &[JsValue::from(&key)]).await?;
    let Some(text) =
        Reflect::get(&res, &JsValue::from(&key))
            .map_err(|e| ext::js_err("Error reading session storage result", e))?
            .as_string() else {
            return Ok(None);
        };
    return Ok(
        Some(serde_json::from_str(&text).map_err(|e| format!("Error parsing login navigation state: {}", e))?),
    );
}

fn main() {
    console_error_panic_hook::set_once();
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NavigationDetails {
    frame_id: i64,
    tab_id: f64,
    url: String,
}

#[wasm_bindgen]
pub fn on_alarm(alarm: JsValue) {
    let Some(name) = Reflect::get(&alarm, &JsValue::from_str("name")).ok().and_then(|n| n.as_string()) else {
        return;
    };
    let Some(tab_id) = name.strip_prefix(POLICING_PREFIX).and_then(|t| t.parse::<f64>().ok()) else {
        return;
    };
    spawn_logged(async move {
        end_policing(tab_id).await?;
        return Ok(());
    });
}

#[wasm_bindgen]
pub fn on_main_frame_request(details: JsValue) {
    spawn_logged(async move {
        let details: NavigationDetails = ext::from_js(&details)?;
        if details.frame_id != 0 {
            return Ok(());
        }
        let Some(policing) = load_policing(details.tab_id).await? else {
            return Ok(());
        };
        let Ok(origin) = verify::secure_origin(&details.url) else {
            return Ok(());
        };
        if policing.provider_origins.contains(&origin) {
            end_policing(details.tab_id).await?;
        }
        return Ok(());
    });
}

#[wasm_bindgen]
pub fn on_message(req: JsValue, sender: JsValue, send_response: js_sys::Function) {
    let req = match ext::from_js::<background_ipc::Req>(&req) {
        Ok(r) => r,
        Err(e) => {
            web_sys::console::warn_1(&format!("Ignoring unrecognized message: {}", e).into());
            return;
        },
    };
    let resp;
    match req.to_server_req() {
        background_ipc::ServerReq::StartLogin(responder, start_login) => {
            wasm_bindgen_futures::spawn_local(async move {
                let res = async {
                    let extension_url =
                        ext::browser_call(&["runtime", "getURL"], &[JsValue::from_str("")])
                            .await?
                            .as_string()
                            .unwrap_or_default();
                    let sender_url =
                        Reflect::get(&sender, &JsValue::from_str("url"))
                            .ok()
                            .and_then(|u| u.as_string())
                            .unwrap_or_default();
                    if extension_url.is_empty() || !sender_url.starts_with(&extension_url) {
                        return Err(format!("Refusing login request from [{}]", sender_url));
                    }
                    let StartLogin { initiate_login_url, issuer, provider_origins, rp_origin, tab_id } = start_login;
                    end_policing(tab_id).await?;
                    let existing: Vec<serde_json::Value> =
                        ext::from_js(
                            &ext::browser_call(&["declarativeNetRequest", "getSessionRules"], &[]).await?,
                        )?;
                    let mut next_id =
                        existing.iter().filter_map(|r| r.get("id").and_then(|i| i.as_i64())).max().unwrap_or(0) +
                            1;
                    let mut rules = vec![serde_json::json!({
                        "id": next_id,
                        "priority": 1,
                        "action": {
                            "type": "block"
                        },
                        "condition": {
                            "tabIds":[tab_id as i64],
                            "resourceTypes":["main_frame"]
                        }
                    })];
                    for origin in std::iter::once(&rp_origin).chain(provider_origins.iter()) {
                        next_id += 1;
                        rules.push(serde_json::json!({
                            "id": next_id,
                            "priority": 2,
                            "action": {
                                "type": "allow"
                            },
                            "condition": {
                                "tabIds":[tab_id as i64],
                                "resourceTypes":["main_frame"],
                                "urlFilter": format !("|{}/", origin)
                            }
                        }));
                    }
                    let policing = Policing {
                        rule_ids: rules.iter().filter_map(|r| r.get("id").and_then(|i| i.as_i64())).collect(),
                        issuer: issuer,
                        provider_origins: provider_origins,
                        rp_origin: rp_origin,
                    };
                    ext::browser_call(
                        &["declarativeNetRequest", "updateSessionRules"],
                        &[ext::to_js(&serde_json::json!({
                            "addRules": rules
                        }))?],
                    ).await?;
                    let key = policing_key(tab_id);
                    let o = js_sys::Object::new();
                    Reflect::set(
                        &o,
                        &JsValue::from(&key),
                        &JsValue::from(
                            serde_json::to_string(
                                &policing,
                            ).map_err(|e| format!("Error serializing login navigation state: {}", e))?,
                        ),
                    ).unwrap();
                    ext::browser_call(&["storage", "session", "set"], &[o.into()]).await?;
                    ext::browser_call(&["alarms", "create"], &[JsValue::from(&key), ext::to_js(&serde_json::json!({
                        "delayInMinutes": 2.
                    }))?]).await?;
                    ext::browser_call(
                        &["tabs", "update"],
                        &[JsValue::from_f64(tab_id), ext::to_js(&serde_json::json!({
                            "url": initiate_login_url
                        }))?],
                    ).await?;
                    return Ok::<(), String>(());
                }.await;
                let resp = match res {
                    Ok(()) => responder(()),
                    Err(e) => background_ipc::ServerResp::err(e),
                };
                if let Err(e) = send_response.call1(&JsValue::NULL, &ext::server_resp_to_js(&resp.0)) {
                    web_sys::console::warn_1(&ext::js_err("Error responding", e).into());
                }
            });
            return;
        },
        background_ipc::ServerReq::PageDescription(responder, page_description) => {
            resp = responder(());
            let tab_id =
                Reflect::get(&sender, &JsValue::from_str("tab"))
                    .ok()
                    .and_then(|t| Reflect::get(&t, &JsValue::from_str("id")).ok())
                    .and_then(|i| i.as_f64());
            if let Some(tab_id) = tab_id {
                wasm_bindgen_futures::spawn_local(async move {
                    let res = async {
                        let mut page_kind = page_description.page_kind;
                        if matches!(page_kind, PageKind::ProviderAccount | PageKind::KnownProviderAccount) &&
                            store::load().await?.registration_disabled {
                            page_kind = PageKind::Unmarked;
                        }
                        let (text, color, icon) = match page_kind {
                            PageKind::ProviderAccount => (msg::badge_register(), "#2a7a2a", "active"),
                            PageKind::Login => (msg::badge_sign_in(), "#2a4a9a", "active"),
                            PageKind::KnownProviderAccount => (msg::badge_register(), "#6e7078", "active"),
                            PageKind::Unmarked => (String::new(), "#000000", "inactive"),
                        };
                        ext::browser_call(&["action", "setBadgeText"], &[ext::to_js(&serde_json::json!({
                            "tabId": tab_id,
                            "text": text
                        }))?]).await?;
                        ext::browser_call(&["action", "setBadgeBackgroundColor"], &[ext::to_js(&serde_json::json!({
                            "tabId": tab_id,
                            "color": color
                        }))?]).await?;
                        ext::browser_call(&["action", "setIcon"], &[ext::to_js(&serde_json::json!({
                            "tabId": tab_id,
                            "path": {
                                "16": format !("icons/{}16.png", icon),
                                "32": format !("icons/{}32.png", icon),
                                "48": format !("icons/{}48.png", icon),
                                "128": format !("icons/{}128.png", icon),
                            }
                        }))?]).await?;
                        return Ok::<(), String>(());
                    }.await;
                    if let Err(e) = res {
                        web_sys::console::warn_1(&format!("Error setting badge and icon: {}", e).into());
                    }
                });
            }
        },
    }
    if let Err(e) = send_response.call1(&JsValue::NULL, &ext::server_resp_to_js(&resp.0)) {
        web_sys::console::warn_1(&ext::js_err("Error responding", e).into());
    }
}

#[wasm_bindgen]
pub fn on_navigation_error(details: JsValue) {
    spawn_logged(async move {
        let details: NavigationDetails = ext::from_js(&details)?;
        if details.frame_id != 0 {
            return Ok(());
        }
        let Some(policing) = load_policing(details.tab_id).await? else {
            return Ok(());
        };
        let origin = verify::secure_origin(&details.url).ok();
        if origin.as_ref() == Some(&policing.rp_origin) ||
            origin.as_ref().is_some_and(|o| policing.provider_origins.contains(o)) {
            return Ok(());
        }
        end_policing(details.tab_id).await?;
        let page =
            ext::browser_call(&["runtime", "getURL"], &[JsValue::from_str("blocked.html")])
                .await?
                .as_string()
                .ok_or_else(|| "runtime.getURL didn't return a string".to_string())?;
        let mut query = vec![];
        for (
            k,
            v,
        ) in [("blocked_url", &details.url), ("rp_origin", &policing.rp_origin), ("issuer", &policing.issuer)] {
            query.push(format!("{}={}", k, String::from(js_sys::encode_uri_component(v))));
        }
        ext::browser_call(&["tabs", "update"], &[JsValue::from_f64(details.tab_id), ext::to_js(&serde_json::json!({
            "url": format !("{}?{}", page, query.join("&"))
        }))?]).await?;
        return Ok(());
    });
}

#[wasm_bindgen]
pub fn on_tab_removed(tab_id: f64) {
    spawn_logged(async move {
        end_policing(tab_id).await?;
        return Ok(());
    });
}

#[derive(Serialize, Deserialize)]
struct Policing {
    issuer: String,
    provider_origins: Vec<String>,
    rp_origin: String,
    rule_ids: Vec<i64>,
}

fn policing_key(tab_id: f64) -> String {
    return format!("{}{}", POLICING_PREFIX, tab_id as i64);
}

fn spawn_logged(f: impl std::future::Future<Output = Result<(), String>> + 'static) {
    wasm_bindgen_futures::spawn_local(async move {
        if let Err(e) = f.await {
            web_sys::console::warn_1(&e.into());
        }
    });
}
