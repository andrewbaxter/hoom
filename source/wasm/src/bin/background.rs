use {
    hoom_protocol::ipc::{
        PageKind,
        background_ipc,
    },
    hoom_wasm::{
        ext,
        msg,
        store,
    },
    js_sys::Reflect,
    wasm_bindgen::{
        JsValue,
        prelude::wasm_bindgen,
    },
};

fn main() {
    console_error_panic_hook::set_once();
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
