use {
    hoom_protocol::{
        META_NAME_LOGIN,
        META_NAME_PROVIDER_ACCOUNT,
        ipc::{
            KnownProviderAccountPage,
            LoginPage,
            PageDescription,
            PageKind,
            PageScan,
            ProviderAccountPage,
            ScannedPage,
            StartLoginResp,
            background_ipc::ReqTrait,
            content_ipc,
        },
        known_providers::{
            KnownProvider,
            self,
        },
    },
    hoom_wasm::ext,
    js_sys::Reflect,
    std::{
        cell::RefCell,
        rc::Rc,
    },
    wasm_bindgen::{
        JsCast,
        JsValue,
        closure::Closure,
    },
    wasm_bindgen_futures::{
        JsFuture,
        spawn_local,
    },
    web_sys::{
        HtmlHeadElement,
        MutationObserver,
        MutationObserverInit,
    },
};

fn main() {
    console_error_panic_hook::set_once();
    let Some(head) = gloo::utils::document().head() else {
        return;
    };

    enum PageMeta {
        KnownProviderAccount(&'static KnownProvider),
        Login(String),
        ProviderAccount(String),
        Unmarked,
    }

    fn meta_content(head: &HtmlHeadElement, name: &str) -> Option<String> {
        let children = head.children();
        for i in 0 .. children.length() {
            let Some(c) = children.item(i) else {
                continue;
            };
            if c.local_name() == "meta" && c.get_attribute("name").as_deref() == Some(name) {
                return c.get_attribute("content");
            }
        }
        return None;
    }

    fn page_meta(head: &HtmlHeadElement) -> PageMeta {
        if let Some(m) = meta_content(head, META_NAME_PROVIDER_ACCOUNT) {
            return PageMeta::ProviderAccount(m);
        }
        if let Some(m) = meta_content(head, META_NAME_LOGIN) {
            return PageMeta::Login(m);
        }
        let page_origin = gloo::utils::window().location().origin().unwrap_or_default();
        if let Some(k) = known_providers::for_page_origin(&page_origin) {
            return PageMeta::KnownProviderAccount(k);
        }
        return PageMeta::Unmarked;
    }

    fn notify_page_description(head: &HtmlHeadElement, last_page_description: &RefCell<Option<String>>) {
        let req = PageDescription { page_kind: match page_meta(head) {
            PageMeta::ProviderAccount(_) => PageKind::ProviderAccount,
            PageMeta::Login(_) => PageKind::Login,
            PageMeta::KnownProviderAccount(_) => PageKind::KnownProviderAccount,
            PageMeta::Unmarked => PageKind::Unmarked,
        } }.to_enum();
        let key = serde_json::to_string(&req).ok();
        if *last_page_description.borrow() == key {
            return;
        }
        *last_page_description.borrow_mut() = key;
        spawn_local(async move {
            let res = async {
                ext::browser_call(&["runtime", "sendMessage"], &[ext::to_js(&req)?]).await?;
                return Ok::<(), String>(());
            }.await;
            if let Err(e) = res {
                web_sys::console::debug_1(&format!("Couldn't notify the background script: {}", e).into());
            }
        });
    }

    let listener = Closure::<dyn FnMut(JsValue, JsValue, js_sys::Function) -> JsValue>::new({
        let head = head.clone();
        move |req: JsValue, _sender: JsValue, send_response: js_sys::Function| {
            fn respond(send_response: &js_sys::Function, resp: &[u8]) {
                if let Err(e) = send_response.call1(&JsValue::NULL, &ext::server_resp_to_js(resp)) {
                    web_sys::console::warn_1(&ext::js_err("Error responding", e).into());
                }
            }

            let Ok(req) = ext::from_js::<content_ipc::Req>(&req) else {
                return JsValue::UNDEFINED;
            };
            match req.to_server_req() {
                content_ipc::ServerReq::ScanPage(responder, _) => {
                    let page = match page_meta(&head) {
                        PageMeta::ProviderAccount(provider_account_meta) => ScannedPage::ProviderAccount(
                            ProviderAccountPage {
                                provider_account_meta: provider_account_meta,
                                base_url: gloo::utils::document().base_uri().ok().flatten().unwrap_or_default(),
                                icon_link_href: head
                                    .query_selector("link[rel~=\"icon\"]")
                                    .ok()
                                    .flatten()
                                    .and_then(|e| e.get_attribute("href")),
                            },
                        ),
                        PageMeta::Login(login_meta) => ScannedPage::Login(LoginPage { login_meta: login_meta }),
                        PageMeta::KnownProviderAccount(known_provider) => ScannedPage::KnownProviderAccount(
                            KnownProviderAccountPage {
                                account_id_meta: known_provider
                                    .account_id_meta_name
                                    .as_ref()
                                    .and_then(|n| meta_content(&head, n)),
                            },
                        ),
                        PageMeta::Unmarked => ScannedPage::Unmarked,
                    };
                    let resp = responder(PageScan {
                        url: gloo::utils::window().location().href().unwrap_or_default(),
                        page: page,
                    });
                    respond(&send_response, &resp.0);
                    return JsValue::UNDEFINED;
                },
                content_ipc::ServerReq::StartLogin(responder, start_login) => {
                    spawn_local(async move {
                        let resp = match async {
                            let start_url =
                                web_sys::Url::new(
                                    &start_login.start_url,
                                ).map_err(|e| ext::js_err("Invalid start URL", e))?;
                            let page_origin =
                                gloo::utils::window()
                                    .location()
                                    .origin()
                                    .map_err(|e| ext::js_err("Error reading page origin", e))?;
                            if start_url.origin() != page_origin {
                                return Err("Start endpoint is not on the page's origin".to_string());
                            }
                            let global = js_sys::global();
                            let mut fetch_this: JsValue = global.clone().into();
                            let mut fetch =
                                Reflect::get(&global, &JsValue::from_str("fetch")).unwrap_or(JsValue::UNDEFINED);
                            if let Ok(content) = Reflect::get(&global, &JsValue::from_str("content")) {
                                if let Ok(content_fetch) = Reflect::get(&content, &JsValue::from_str("fetch")) {
                                    if content_fetch.is_function() {
                                        fetch_this = content;
                                        fetch = content_fetch;
                                    }
                                }
                            }
                            let fetch =
                                fetch
                                    .dyn_into::<js_sys::Function>()
                                    .map_err(|_| "fetch is not available".to_string())?;
                            let init = ext::to_js(&serde_json::json!({
                                "method": "POST",
                                "credentials": "same-origin",
                                "headers": {
                                    "Content-Type": "application/json",
                                    "Accept": "application/json",
                                },
                                "body": serde_json:: to_string(
                                    &start_login.body
                                ).map_err(|e| format!("Error serializing start request: {}", e)) ?,
                            }))?;
                            let resp =
                                JsFuture::from(
                                    fetch
                                        .call2(&fetch_this, &JsValue::from(start_url.href()), &init)
                                        .map_err(|e| ext::js_err("Error calling start endpoint", e))?
                                        .dyn_into::<js_sys::Promise>()
                                        .map_err(|_| "fetch didn't return a promise".to_string())?,
                                )
                                    .await
                                    .map_err(|e| ext::js_err("Error calling start endpoint", e))?;
                            let status =
                                Reflect::get(&resp, &JsValue::from_str("status"))
                                    .ok()
                                    .and_then(|s| s.as_f64())
                                    .ok_or_else(|| "Start endpoint response has no status".to_string())?;
                            let text_fn =
                                Reflect::get(&resp, &JsValue::from_str("text"))
                                    .ok()
                                    .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
                                    .ok_or_else(|| "Start endpoint response has no body".to_string())?;
                            let body =
                                JsFuture::from(
                                    text_fn
                                        .call0(&resp)
                                        .map_err(|e| ext::js_err("Error reading start response", e))?
                                        .dyn_into::<js_sys::Promise>()
                                        .map_err(|_| "Response text didn't return a promise".to_string())?,
                                )
                                    .await
                                    .map_err(|e| ext::js_err("Error reading start response", e))?
                                    .as_string()
                                    .unwrap_or_default();
                            return Ok::<StartLoginResp, String>(StartLoginResp {
                                status: status as u16,
                                body: body,
                            });
                        }.await {
                            Ok(r) => responder(r),
                            Err(e) => content_ipc::ServerResp::err(e),
                        };
                        respond(&send_response, &resp.0);
                    });
                    return JsValue::TRUE;
                },
            }
        }
    });
    let listener_js: JsValue = listener.into_js_value();
    spawn_local(async move {
        if let Err(e) = ext::browser_call(&["runtime", "onMessage", "addListener"], &[listener_js]).await {
            web_sys::console::warn_1(&e.into());
        }
    });
    let last_page_description = Rc::new(RefCell::new(None));
    notify_page_description(&head, &last_page_description);
    let pending = Rc::new(RefCell::new(false));
    let on_mutation = Closure::<dyn FnMut()>::new({
        let head = head.clone();
        move || {
            if *pending.borrow() {
                return;
            }
            *pending.borrow_mut() = true;
            gloo::timers::callback::Timeout::new(200, {
                let head = head.clone();
                let pending = pending.clone();
                let last_page_description = last_page_description.clone();
                move || {
                    *pending.borrow_mut() = false;
                    notify_page_description(&head, &last_page_description);
                    return;
                }
            }).forget();
            return;
        }
    });
    let observer = match MutationObserver::new(on_mutation.as_ref().unchecked_ref()) {
        Ok(o) => o,
        Err(e) => {
            web_sys::console::warn_1(&ext::js_err("Error creating head observer", e).into());
            return;
        },
    };
    on_mutation.forget();
    let options = MutationObserverInit::new();
    options.set_child_list(true);
    options.set_subtree(true);
    options.set_attributes(true);
    options.set_attribute_filter(&js_sys::Array::of2(&JsValue::from_str("name"), &JsValue::from_str("content")));
    if let Err(e) = observer.observe_with_options(&head, &options) {
        web_sys::console::warn_1(&ext::js_err("Error observing head", e).into());
    }
}
