use {
    crate::js::{
        button_async,
        el_async,
        el_slot,
        notice,
        style_export,
    },
    hoom_protocol::{
        LoginMeta,
        META_NAME_LOGIN,
        META_NAME_PROVIDER_ACCOUNT,
        OpenidConfiguration,
        ProviderAccountMeta,
        StartError,
        StartRequest,
        StartResponse,
        ipc::{
            KnownProviderAccountPage,
            LoginPage,
            ProviderAccountPage,
            ScanPage,
            ScannedPage,
            StartLogin,
        },
        known_providers,
        verify,
    },
    hoom_wasm::{
        ext,
        msg,
        store::{
            Store,
            StoredProviderAccount,
            self,
        },
    },
    rooting::{
        El,
        set_root,
    },
    std::collections::HashMap,
    wasm_bindgen::JsValue,
};

pub fn show() {
    let body = style_export::cont_view_body(style_export::ContViewBodyArgs { children: vec![el_async(async {
        #[derive(Clone, Debug)]
        struct Tab {
            id: f64,
            url: String,
        }

        struct FetchResult {
            body: Vec<u8>,
            content_type: Option<String>,
        }

        async fn fetch_bytes(url: &str, max_size: usize) -> Result<FetchResult, String> {
            let resp =
                gloo::net::http::Request::get(url)
                    .credentials(web_sys::RequestCredentials::Omit)
                    .send()
                    .await
                    .map_err(|e| format!("Error fetching [{}]: {}", url, e))?;
            if !resp.ok() {
                return Err(format!("Fetching [{}] returned status {}", url, resp.status()));
            }
            let content_type = resp.headers().get("content-type");
            if let Some(len) = resp.headers().get("content-length").and_then(|l| l.trim().parse::<usize>().ok()) {
                if len > max_size {
                    return Err(format!("Response from [{}] is too large ({} bytes)", url, len));
                }
            }
            let body = resp.binary().await.map_err(|e| format!("Error reading response from [{}]: {}", url, e))?;
            if body.len() > max_size {
                return Err(format!("Response from [{}] is too large ({} bytes)", url, body.len()));
            }
            return Ok(FetchResult {
                content_type: content_type,
                body: body,
            });
        }

        fn section_register(account: StoredProviderAccount, icon_url: Option<String>, store: &Store) -> El {
            let existing =
                store
                    .find(&account.provider_origin, &account.account_id)
                    .map(|i| store.provider_accounts[i].clone());
            let mut children = vec![style_export::leaf_account_display(style_export::LeafAccountDisplayArgs {
                icon: existing.as_ref().and_then(|e| e.icon_data_url.clone()).or_else(|| icon_url.clone()),
                name: account.label(),
                detail: account.provider_origin.clone(),
            }).root];
            children.push(notice(&if existing.is_some() {
                msg::register_notice_existing()
            } else {
                msg::register_notice_new()
            }));
            let button = style_export::leaf_button(style_export::LeafButtonArgs {
                text: if existing.is_some() {
                    msg::register_button_update()
                } else {
                    msg::register_button_add()
                },
                primary: true,
            }).root;
            let err_slot = el_slot();
            button_async(&button, &err_slot, {
                let account = account.clone();
                let icon_url = icon_url.clone();
                move || {
                    let mut account = account.clone();
                    let icon_url = icon_url.clone();
                    return async move {
                        account.icon_data_url = match &icon_url {
                            Some(url) => async {
                                use base64::Engine;

                                let res = match fetch_bytes(url, 256 * 1024).await {
                                    Ok(r) => r,
                                    Err(e) => {
                                        web_sys::console::warn_1(
                                            &format!("Couldn't fetch icon [{}]: {}", url, e).into(),
                                        );
                                        return None;
                                    },
                                };
                                let content_type = res.content_type.unwrap_or_default();
                                let content_type = content_type.split(';').next().unwrap_or("").trim().to_string();
                                if !content_type.starts_with("image/") {
                                    web_sys::console::warn_1(
                                        &format!("Icon [{}] has non-image content type [{}]", url, content_type).into(),
                                    );
                                    return None;
                                }
                                return Some(
                                    format!(
                                        "data:{};base64,{}",
                                        content_type,
                                        base64::engine::general_purpose::STANDARD.encode(&res.body)
                                    ),
                                );
                            }.await,
                            None => None,
                        };
                        let mut store = store::load().await?;
                        match store.find(&account.provider_origin, &account.account_id) {
                            Some(i) => {
                                account.usage_by_container_id =
                                    std::mem::take(&mut store.provider_accounts[i].usage_by_container_id);
                                store.provider_accounts[i] = account;
                            },
                            None => {
                                store.provider_accounts.push(account);
                            },
                        }
                        store::save(&store).await?;
                        show();
                        return Ok(());
                    };
                }
            });
            children.push(
                style_export::cont_button_row(style_export::ContButtonRowArgs { children: vec![button] }).root,
            );
            children.push(err_slot);
            return style_export::cont_section(style_export::ContSectionArgs {
                title: msg::register_title(),
                children: children,
            }).root;
        }

        async fn tab_request<
            I: hoom_protocol::ipc::content_ipc::ReqTrait,
        >(tab: &Tab, req: I) -> Result<I::Resp, String> {
            let res =
                ext::browser_call(
                    &["tabs", "sendMessage"],
                    &[JsValue::from_f64(tab.id), ext::to_js(&req.to_enum())?],
                ).await?;
            match ext::from_js::<glove::Resp<I::Resp>>(&res)? {
                glove::Resp::Ok(v) => return Ok(v),
                glove::Resp::Err(e) => return Err(e),
            }
        }

        let (tab, container_id) = {
            let tabs = ext::browser_call(&["tabs", "query"], &[ext::to_js(&serde_json::json!({
                "active": true,
                "currentWindow": true
            }))?]).await?;
            let tabs: Vec<serde_json::Value> = ext::from_js(&tabs)?;
            let tab = tabs.into_iter().next().ok_or_else(|| "No active tab".to_string())?;
            let id = tab.get("id").and_then(|x| x.as_f64()).ok_or_else(|| "Active tab has no id".to_string())?;
            let url = tab.get("url").and_then(|x| x.as_str()).ok_or_else(|| msg::popup_tab_blocked())?.to_string();
            let container_id = tab.get("cookieStoreId").and_then(|x| x.as_str()).unwrap_or_default().to_string();
            (Tab {
                id: id,
                url: url,
            }, container_id)
        };
        let page_origin = match verify::secure_origin(&tab.url) {
            Ok(o) => o,
            Err(_) => {
                return Ok(vec![notice(&msg::popup_not_secure())]);
            },
        };
        let scan = match tab_request(&tab, ScanPage {}).await {
            Ok(s) => s,
            Err(e) => {
                web_sys::console::warn_1(&format!("Couldn't reach the page: {}", e).into());
                return Ok(vec![notice(&msg::popup_no_access())]);
            },
        };
        if verify::secure_origin(&scan.url).ok().as_ref() != Some(&page_origin) {
            return Err(msg::popup_page_changed());
        }
        let store = store::load().await?;
        let scanned_page = match scan.page {
            ScannedPage::ProviderAccount(_) | ScannedPage::KnownProviderAccount(_) if store.registration_disabled => {
                ScannedPage::Unmarked
            },
            p => p,
        };
        let section = match scanned_page {
            ScannedPage::ProviderAccount(ProviderAccountPage { provider_account_meta, base_url, icon_link_href }) => {
                let meta: ProviderAccountMeta =
                    serde_json::from_str(
                        &provider_account_meta,
                    ).map_err(|e| msg::popup_page_meta_invalid(META_NAME_PROVIDER_ACCOUNT, &e.to_string()))?;
                let provider_origin = match &meta.provider_origin {
                    Some(p) => verify::provider_origin(
                        p,
                    ).map_err(|e| msg::popup_page_meta_invalid(META_NAME_PROVIDER_ACCOUNT, &e))?,
                    None => page_origin.clone(),
                };
                let oidc_discovery_url = match &meta.oidc_discovery_url {
                    Some(d) => Some(verify::provider_url(&provider_origin, d)?),
                    None => None,
                };
                let icon_url =
                    web_sys::Url::new_with_base(
                        meta.icon_url.as_deref().or(icon_link_href.as_deref()).unwrap_or("/favicon.ico"),
                        &base_url,
                    )
                        .ok()
                        .map(|u| u.href());
                section_register(StoredProviderAccount {
                    provider_origin: provider_origin,
                    account_id: meta.account_id,
                    display_name: meta.display_name,
                    icon_data_url: None,
                    oidc_discovery_url: oidc_discovery_url,
                    usage_by_container_id: HashMap::new(),
                }, icon_url, &store)
            },
            ScannedPage::KnownProviderAccount(KnownProviderAccountPage { account_id_meta }) => {
                let known_provider =
                    known_providers::for_page_origin(
                        &page_origin,
                    ).ok_or_else(|| format!("Page [{}] claims to be a known provider but isn't", page_origin))?;
                let account_id = account_id_meta.unwrap_or_default();
                section_register(StoredProviderAccount {
                    provider_origin: known_provider.origin.clone(),
                    display_name: if account_id.is_empty() {
                        Some(known_provider.display_name.clone())
                    } else {
                        None
                    },
                    account_id: account_id,
                    icon_data_url: None,
                    oidc_discovery_url: None,
                    usage_by_container_id: HashMap::new(),
                }, Some(format!("{}/favicon.ico", known_provider.origin)), &store)
            },
            ScannedPage::Unmarked => notice(&msg::popup_nothing()),
            ScannedPage::Login(LoginPage { login_meta }) => {
                fn lookup(provider_origin: &str) -> Option<&'static known_providers::KnownProvider> {
                    return known_providers::all().iter().find(|p| p.origin == provider_origin);
                }

                let login: LoginMeta =
                    serde_json::from_str(
                        &login_meta,
                    ).map_err(|e| msg::popup_page_meta_invalid(META_NAME_LOGIN, &e.to_string()))?;
                let page_url = scan.url;
                let rp_origin = page_origin;
                let mut accepted_provider_origins = vec![];
                let mut problems = vec![];
                for p in &login.providers {
                    match verify::provider_origin(p) {
                        Ok(o) => accepted_provider_origins.push(o),
                        Err(e) => problems.push(e),
                    }
                }
                let accepted_accounts: Vec<&StoredProviderAccount> =
                    store
                        .provider_accounts
                        .iter()
                        .filter(
                            |a| verify::provider_accepted(
                                &accepted_provider_origins,
                                login.open,
                                &a.provider_origin,
                                lookup(&a.provider_origin).is_some(),
                            ),
                        )
                        .collect();
                let mut provider_origins_without_accounts = vec![];
                for provider_origin in &accepted_provider_origins {
                    if !store.registration_disabled &&
                        !store.provider_accounts.iter().any(|a| &a.provider_origin == provider_origin) {
                        provider_origins_without_accounts.push(provider_origin.clone());
                    }
                }
                let mut used_here: Vec<(&StoredProviderAccount, f64)> = vec![];
                let mut unused_here: Vec<(&StoredProviderAccount, f64)> = vec![];
                for a in accepted_accounts {
                    let usage = a.usage_by_container_id.get(&container_id);
                    match usage.and_then(|u| u.last_used_ms_by_rp_origin.get(&rp_origin)) {
                        Some(t) => used_here.push((a, *t)),
                        None => unused_here.push((a, usage.map(|u| u.last_used_ms).unwrap_or(f64::MIN))),
                    }
                }
                used_here.sort_by(|a, b| b.1.total_cmp(&a.1));
                unused_here.sort_by(|a, b| b.1.total_cmp(&a.1));
                let mut ordered = vec![];
                ordered.extend(used_here.into_iter().map(|(a, _)| (a, true)));
                ordered.extend(unused_here.into_iter().map(|(a, _)| (a, false)));
                let account_buttons: Vec<(El, &StoredProviderAccount)> =
                    ordered
                        .into_iter()
                        .map(
                            |(account, is_used_here)| (
                                style_export::leaf_account_button(style_export::LeafAccountButtonArgs {
                                    icon: account.icon_data_url.clone(),
                                    name: account.label(),
                                    detail: account.provider_origin.clone(),
                                    faded: !is_used_here,
                                }).root,
                                account,
                            ),
                        )
                        .collect();
                let mut suggestions = vec![];
                for provider_origin in &provider_origins_without_accounts {
                    let button = style_export::leaf_suggestion_button(style_export::LeafSuggestionButtonArgs {
                        name: msg::sign_in_suggestion(),
                        detail: provider_origin.clone(),
                    }).root;
                    button.ref_on("click", {
                        let provider_origin = provider_origin.clone();
                        move |_| {
                            let provider_origin = provider_origin.clone();
                            wasm_bindgen_futures::spawn_local(async move {
                                let res = async {
                                    ext::browser_call(&["tabs", "create"], &[ext::to_js(&serde_json::json!({
                                        "url": provider_origin
                                    }))?]).await?;
                                    return Ok(()) as Result<(), String>;
                                }.await;
                                match res {
                                    Ok(()) => {
                                        _ = gloo::utils::window().close();
                                    },
                                    Err(e) => web_sys::console::error_1(&e.into()),
                                }
                            });
                        }
                    });
                    suggestions.push(button);
                }
                let err_slot = el_slot();
                let mut children = vec![];
                if account_buttons.is_empty() {
                    children.push(notice(&if !suggestions.is_empty() {
                        msg::sign_in_no_accounts_suggestions()
                    } else if store.registration_disabled && (login.open || !accepted_provider_origins.is_empty()) {
                        msg::sign_in_no_accounts_registration_disabled()
                    } else if login.open {
                        msg::sign_in_no_accounts_open()
                    } else {
                        msg::sign_in_no_providers()
                    }));
                }
                let mut rows: Vec<El> = account_buttons.iter().map(|(b, _)| b.clone()).collect();
                rows.extend(suggestions);
                if !rows.is_empty() {
                    children.push(style_export::cont_list(style_export::ContListArgs { children: rows }).root);
                }
                children.push(err_slot.clone());
                for p in problems {
                    children.push(
                        style_export::leaf_err_block(
                            style_export::LeafErrBlockArgs { data: msg::sign_in_ignored_provider(&p) },
                        ).root,
                    );
                }
                for (button, account) in account_buttons {
                    button_async(&button, &err_slot, {
                        let tab = tab.clone();
                        let page_url = page_url.clone();
                        let rp_origin = rp_origin.clone();
                        let container_id = container_id.clone();
                        let start = login.start.clone();
                        let account = account.clone();
                        move || {
                            let tab = tab.clone();
                            let page_url = page_url.clone();
                            let rp_origin = rp_origin.clone();
                            let container_id = container_id.clone();
                            let start = start.clone();
                            let account = account.clone();
                            return async move {
                                let provider_origin = account.provider_origin.clone();
                                let start_resp = tab_request(&tab, StartLogin {
                                    start_url: verify::resolve_same_origin(&page_url, &start)?,
                                    body: StartRequest {
                                        provider: provider_origin.clone(),
                                        oidc_discovery_url: account.oidc_discovery_url.clone(),
                                    },
                                }).await?;
                                if !(200 .. 300).contains(&start_resp.status) {
                                    if let Ok(e) = serde_json::from_str::<StartError>(&start_resp.body) {
                                        return Err(msg::sign_in_start_rejected(&rp_origin, &e.error));
                                    }
                                    return Err(
                                        format!("Start endpoint returned {}: {}", start_resp.status, start_resp.body),
                                    );
                                }
                                let start_resp: StartResponse =
                                    serde_json::from_str(
                                        &start_resp.body,
                                    ).map_err(|e| format!("Invalid start response [{}]: {}", start_resp.body, e))?;

                                enum AuthorizationEndpointSource {
                                    OidcDiscoveryUrl(String),
                                    AuthorizationEndpoint(String),
                                }

                                let mut sources = vec![];
                                if let Some(k) = lookup(&provider_origin) {
                                    if let Some(e) = &k.authorization_endpoint {
                                        sources.push(AuthorizationEndpointSource::AuthorizationEndpoint(e.clone()));
                                    }
                                    for d in &k.oidc_discovery_urls {
                                        sources.push(AuthorizationEndpointSource::OidcDiscoveryUrl(d.clone()));
                                    }
                                }
                                if let Some(d) = &account.oidc_discovery_url {
                                    sources.push(AuthorizationEndpointSource::OidcDiscoveryUrl(d.clone()));
                                }
                                if sources.is_empty() {
                                    sources.push(
                                        AuthorizationEndpointSource::OidcDiscoveryUrl(
                                            format!("{}/.well-known/openid-configuration", provider_origin),
                                        ),
                                    );
                                }
                                let mut last_err = None;
                                let mut matched = false;
                                for source in sources {
                                    let endpoint = match source {
                                        AuthorizationEndpointSource::AuthorizationEndpoint(e) => verify::provider_url(
                                            &provider_origin,
                                            &e,
                                        )?,
                                        AuthorizationEndpointSource::OidcDiscoveryUrl(d) => {
                                            let d = verify::provider_url(&provider_origin, &d)?;
                                            let doc = fetch_bytes(&d, 1024 * 1024).await?;
                                            let doc: OpenidConfiguration =
                                                serde_json::from_slice(
                                                    &doc.body,
                                                ).map_err(|e| format!("Error parsing JSON from [{}]: {}", d, e))?;
                                            verify::provider_url(&provider_origin, &doc.authorization_endpoint)?
                                        },
                                    };
                                    match verify::check_authorization_url(&start_resp.authorization_url, &endpoint) {
                                        Ok(()) => {
                                            matched = true;
                                            break;
                                        },
                                        Err(e) => {
                                            last_err = Some(e);
                                        },
                                    }
                                }
                                if !matched {
                                    return Err(
                                        last_err.unwrap_or_else(
                                            || "Provider published no authorization endpoint".to_string(),
                                        ),
                                    );
                                }
                                let url =
                                    verify::with_login_hint(&start_resp.authorization_url, &account.account_id)?;
                                let mut store = store::load().await?;
                                if let Some(i) = store.find(&provider_origin, &account.account_id) {
                                    let now_ms = js_sys::Date::now();
                                    let usage =
                                        store.provider_accounts[i]
                                            .usage_by_container_id
                                            .entry(container_id.clone())
                                            .or_default();
                                    usage.last_used_ms = now_ms;
                                    usage.last_used_ms_by_rp_origin.insert(rp_origin.clone(), now_ms);
                                }
                                store::save(&store).await?;
                                ext::browser_call(
                                    &["tabs", "update"],
                                    &[JsValue::from_f64(tab.id), ext::to_js(&serde_json::json!({
                                        "url": url
                                    }))?],
                                ).await?;
                                _ = gloo::utils::window().close();
                                return Ok(());
                            };
                        }
                    });
                }
                style_export::cont_section(style_export::ContSectionArgs {
                    title: msg::sign_in_title(),
                    children: children,
                }).root
            },
        };
        return Ok(vec![section]) as Result<_, String>;
    })] }).root;
    set_root(vec![style_export::cont_root(style_export::ContRootArgs {
        popup: true,
        children: vec![body],
    }).root]);
    if let Some(root) = gloo::utils::document().document_element() {
        _ = root.set_attribute("lang", &msg::locale());
    }
}
