use {
    crate::{
        ext,
        js::{
            button_async,
            el_async,
            el_slot,
            style_export,
        },
        state::{
            Page,
            goto,
        },
        store::{
            Store,
            StoredAccount,
            self,
        },
    },
    hoom_protocol::{
        IdentityMeta,
        LoginMeta,
        OpenidConfiguration,
        StartError,
        StartRequest,
        StartResponse,
        known,
        verify,
    },
    rooting::El,
    serde::Deserialize,
    std::collections::HashMap,
    wasm_bindgen::JsCast,
    web_sys::HtmlInputElement,
};

pub const MAX_ICON_SIZE: usize = 256 * 1024;

pub fn build() -> El {
    let manage = style_export::leaf_menu_button_manage().root;
    manage.ref_on("click", |_| {
        wasm_bindgen_futures::spawn_local(async {
            match ext::open_options_page().await {
                Ok(()) => ext::close_popup(),
                Err(e) => web_sys::console::error_1(&e.into()),
            }
        });
    });
    return style_export::cont_page(style_export::ContPageArgs {
        title: "hoom".to_string(),
        menu: vec![manage],
        children: vec![el_async(async {
            let tab = ext::active_tab().await?;
            let page_origin = match verify::page_origin(&tab.url) {
                Ok(o) => o,
                Err(_) => {
                    return Ok(
                        vec![
                            notice("hoom only works on https pages (and http pages on localhost, for development)."),
                        ],
                    );
                },
            };
            let known = known::lookup(&page_origin);
            let page: PageState = match ext::tab_send(&tab, &serde_json::json!({
                "kind": "get_page",
                "meta_names": known.and_then(|k| k.prefill_meta.clone()).into_iter().collect::< Vec < _ >>(),
            })).await {
                Ok(p) => p,
                Err(e) => {
                    return Ok(
                        vec![
                            notice(
                                "hoom can't see this page. It only works after the page has loaded, and on Firefox it needs access to websites (Permissions tab in about:addons).",
                            ),
                            style_export::leaf_err_block(style_export::LeafErrBlockArgs { data: e }).root,
                        ],
                    );
                },
            };
            if verify::page_origin(&page.url).ok().as_ref() != Some(&page_origin) {
                return Err("The page changed while the popup was opening; close and reopen hoom.".to_string());
            }
            let store = store::load().await?;
            let mut out = vec![];
            if let Some(identity) = page.identity {
                let discovery = match &identity.discovery {
                    Some(d) => Some(verify::provider_url(&page_origin, d)?),
                    None => None,
                };
                out.push(section_register(Registration {
                    provider: page_origin.clone(),
                    provider_name: page_origin.clone(),
                    account: identity.account,
                    name: identity.name,
                    icon_url: page.identity_icon,
                    discovery: discovery,
                    manual: None,
                }, &store));
            } else if let Some(known) = known {
                let prefill =
                    known.prefill_meta.as_ref().and_then(|m| page.head_meta.get(m)).cloned().unwrap_or_default();
                out.push(section_register(Registration {
                    provider: page_origin.clone(),
                    provider_name: known.name.clone(),
                    account: prefill,
                    name: None,
                    icon_url: page.favicon,
                    discovery: None,
                    manual: Some(known.account_hint.clone()),
                }, &store));
            }
            if let Some(login) = page.login {
                out.push({
                    let page_url = page.url;
                    let rp_origin = page_origin;
                    let store = &store;
                    let mut providers = vec![];
                    let mut problems = vec![];
                    for p in &login.providers {
                        match verify::provider_origin(p) {
                            Ok(o) => providers.push(o),
                            Err(e) => problems.push(e),
                        }
                    }
                    let err_slot = el_slot();
                    let accounts: Vec<&StoredAccount> =
                        store
                            .accounts
                            .iter()
                            .filter(
                                |a| verify::provider_accepted(
                                    &providers,
                                    login.open,
                                    &a.provider,
                                    known::lookup(&a.provider).is_some(),
                                ),
                            )
                            .collect();
                    let mut missing = vec![];
                    for provider in &providers {
                        if store.matching(provider).is_empty() {
                            missing.push(provider.clone());
                        }
                    }
                    let mut used: Vec<(&StoredAccount, f64)> = vec![];
                    let mut unused: Vec<&StoredAccount> = vec![];
                    for a in accounts {
                        match a.uses.get(&rp_origin) {
                            Some(t) => used.push((a, *t)),
                            None => unused.push(a),
                        }
                    }
                    used.sort_by(|a, b| b.1.total_cmp(&a.1));
                    unused.sort_by(
                        |a, b| b.last_used.unwrap_or(f64::MIN).total_cmp(&a.last_used.unwrap_or(f64::MIN)),
                    );
                    let mut ordered = vec![];
                    ordered.extend(used.into_iter().map(|(a, _)| (a, true)));
                    ordered.extend(unused.into_iter().map(|a| (a, false)));
                    let mut rows = vec![];
                    for (account, used_here) in ordered {
                        let button = style_export::leaf_account_button(style_export::LeafAccountButtonArgs {
                            icon: account.icon.clone(),
                            name: account.display_name(),
                            detail: known::lookup(&account.provider)
                                .map(|k| format!("{} ({})", k.name, account.provider))
                                .unwrap_or_else(|| account.provider.clone()),
                            faded: !used_here,
                        }).root;
                        button_async(&button, &err_slot, {
                            let tab = tab.clone();
                            let page_url = page_url.clone();
                            let rp_origin = rp_origin.clone();
                            let start = login.start.clone();
                            let account = account.clone();
                            move || {
                                let tab = tab.clone();
                                let page_url = page_url.clone();
                                let rp_origin = rp_origin.clone();
                                let start = start.clone();
                                let account = account.clone();
                                return async move {
                                    let provider = account.provider.clone();
                                    let start = verify::resolve_same_origin(&page_url, &start)?;
                                    let res: StartLoginResult = ext::tab_send(&tab, &serde_json::json!({
                                        "kind": "start_login",
                                        "start": start,
                                        "body": StartRequest {
                                            provider: provider.clone(),
                                            discovery: account.discovery.clone(),
                                        }
                                    })).await?;
                                    let body = res.body.unwrap_or_default();
                                    if !res.ok {
                                        let Some(status) = res.status else {
                                            return Err(
                                                res.error.unwrap_or_else(|| "Start endpoint failed".to_string()),
                                            );
                                        };
                                        if let Ok(e) = serde_json::from_str::<StartError>(&body) {
                                            return Err(
                                                format!("{} couldn't start the sign-in: {}", rp_origin, e.error),
                                            );
                                        }
                                        return Err(format!("Start endpoint returned {}: {}", status, body));
                                    }
                                    let resp: StartResponse =
                                        serde_json::from_str(
                                            &body,
                                        ).map_err(|e| format!("Invalid start response [{}]: {}", body, e))?;

                                    enum Source {
                                        Discovery(String),
                                        Endpoint(String),
                                    }

                                    let mut sources = vec![];
                                    if let Some(k) = known::lookup(&provider) {
                                        if let Some(e) = &k.authorization_endpoint {
                                            sources.push(Source::Endpoint(e.clone()));
                                        }
                                        for d in &k.discovery {
                                            sources.push(Source::Discovery(d.clone()));
                                        }
                                    }
                                    if let Some(d) = &account.discovery {
                                        sources.push(Source::Discovery(d.clone()));
                                    }
                                    if sources.is_empty() {
                                        sources.push(Source::Discovery(verify::discovery_url(&provider)));
                                    }
                                    let mut last_err = None;
                                    let mut matched = false;
                                    for source in sources {
                                        let endpoint = match source {
                                            Source::Endpoint(e) => verify::provider_url(&provider, &e)?,
                                            Source::Discovery(d) => {
                                                let d = verify::provider_url(&provider, &d)?;
                                                let doc: OpenidConfiguration = ext::fetch_json(&d).await?;
                                                verify::provider_url(&provider, &doc.authorization_endpoint)?
                                            },
                                        };
                                        match verify::check_authorization_url(&resp.authorization_url, &endpoint) {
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
                                    let url = verify::with_login_hint(&resp.authorization_url, &account.account)?;
                                    let mut store = store::load().await?;
                                    store.record_use(&provider, &account.account, &rp_origin, ext::now_ms());
                                    store::save(&store).await?;
                                    ext::tab_navigate(&tab, &url).await?;
                                    ext::close_popup();
                                    return Ok(());
                                };
                            }
                        });
                        rows.push(button);
                    }
                    for provider in &missing {
                        let known = known::lookup(provider);
                        let button = style_export::leaf_suggestion_button(style_export::LeafSuggestionButtonArgs {
                            name: match known {
                                Some(k) => format!("Register a {} account", k.name),
                                None => "Register an account".to_string(),
                            },
                            detail: provider.clone(),
                        }).root;
                        button.ref_on("click", {
                            let provider = provider.clone();
                            move |_| {
                                let provider = provider.clone();
                                wasm_bindgen_futures::spawn_local(async move {
                                    match ext::open_tab(&provider).await {
                                        Ok(()) => ext::close_popup(),
                                        Err(e) => web_sys::console::error_1(&e.into()),
                                    }
                                });
                            }
                        });
                        rows.push(button);
                    }
                    let mut children = vec![];
                    if rows.is_empty() {
                        children.push(notice(if login.open {
                            "This site accepts hoom login with any provider that lets sites register automatically, but you have no registered accounts. Sign in at your provider, then open hoom there to register."
                        } else {
                            "This site accepts hoom login, but lists no usable providers."
                        }));
                    } else {
                        if rows.len() == missing.len() {
                            children.push(
                                notice(
                                    "This site accepts hoom login, but you have no registered accounts with its providers. Sign in at one of them, then open hoom there (or use the options page) to register.",
                                ),
                            );
                        }
                        children.push(style_export::cont_list(style_export::ContListArgs { children: rows }).root);
                    }
                    children.push(err_slot);
                    for p in problems {
                        children.push(
                            style_export::leaf_err_block(
                                style_export::LeafErrBlockArgs {
                                    data: format!("Ignored provider listed by this site: {}", p),
                                },
                            ).root,
                        );
                    }
                    style_export::cont_section(style_export::ContSectionArgs {
                        title: "Sign in".to_string(),
                        children: children,
                    }).root
                });
            }
            if out.is_empty() {
                out.push(notice("This page doesn't offer hoom registration or login."));
            }
            return Ok(out) as Result<_, String>;
        })],
    }).root;
}

pub async fn fetch_icon(url: &str) -> Option<String> {
    use base64::Engine;

    let res = match ext::fetch_bytes(url, MAX_ICON_SIZE).await {
        Ok(r) => r,
        Err(e) => {
            web_sys::console::warn_1(&format!("Couldn't fetch icon [{}]: {}", url, e).into());
            return None;
        },
    };
    let content_type = res.content_type.unwrap_or_default();
    let content_type = content_type.split(';').next().unwrap_or("").trim().to_string();
    if !content_type.starts_with("image/") {
        web_sys::console::warn_1(&format!("Icon [{}] has non-image content type [{}]", url, content_type).into());
        return None;
    }
    return Some(
        format!("data:{};base64,{}", content_type, base64::engine::general_purpose::STANDARD.encode(&res.body)),
    );
}

fn notice(text: &str) -> El {
    return style_export::leaf_notice(style_export::LeafNoticeArgs { text: text.to_string() }).root;
}

#[derive(Deserialize)]
struct PageState {
    #[serde(default)]
    favicon: Option<String>,
    #[serde(default)]
    head_meta: HashMap<String, String>,
    identity: Option<IdentityMeta>,
    identity_icon: Option<String>,
    login: Option<LoginMeta>,
    url: String,
}

struct Registration {
    account: String,
    discovery: Option<String>,
    icon_url: Option<String>,
    manual: Option<String>,
    name: Option<String>,
    provider: String,
    provider_name: String,
}

fn section_register(reg: Registration, store: &Store) -> El {
    let existing = store.find(&reg.provider, &reg.account).map(|i| store.accounts[i].clone());
    let display = style_export::leaf_account_display(style_export::LeafAccountDisplayArgs {
        icon: existing.as_ref().and_then(|e| e.icon.clone()).or_else(|| reg.icon_url.clone()),
        name: reg.name.clone().unwrap_or_else(|| if reg.account.is_empty() {
            reg.provider_name.clone()
        } else {
            reg.account.clone()
        }),
        detail: reg.provider.clone(),
    }).root;
    let mut children = vec![display];
    let input;
    if let Some(hint) = &reg.manual {
        children.push(
            notice(
                &format!(
                    "{} doesn't publish hoom tags yet, but this is its sign-in origin, so you can register an account here by hand. The account is only used as a login hint.",
                    reg.provider_name
                ),
            ),
        );
        let i = style_export::leaf_input(style_export::LeafInputArgs {
            placeholder: hint.clone(),
            value: reg.account.clone(),
        }).root;
        children.push(i.clone());
        input = Some(i);
    } else {
        children.push(notice(if existing.is_some() {
            "This account is registered. You can refresh its name and icon from the page."
        } else {
            "Registering stores this account in the extension so you can sign in to sites that accept this provider. Check that the provider shown above is the one you expect: its name and icon come from the page, the address does not."
        }));
        input = None;
    }
    let button = style_export::leaf_button(style_export::LeafButtonArgs {
        text: if existing.is_some() && input.is_none() {
            "Update account".to_string()
        } else {
            "Add account".to_string()
        },
        primary: true,
    }).root;
    let err_slot = el_slot();
    button_async(&button, &err_slot, {
        let reg = std::rc::Rc::new(reg);
        let input = input.clone();
        move || {
            let reg = reg.clone();
            let input = input.clone();
            return async move {
                let account = match &input {
                    Some(i) => i.raw().dyn_into::<HtmlInputElement>().unwrap().value().trim().to_string(),
                    None => reg.account.clone(),
                };
                if account.is_empty() {
                    return Err("Enter the account to register".to_string());
                }
                let icon = match &reg.icon_url {
                    Some(u) => fetch_icon(u).await,
                    None => None,
                };
                let mut store = store::load().await?;
                store.upsert(StoredAccount {
                    provider: reg.provider.clone(),
                    account: account,
                    name: reg.name.clone(),
                    icon: icon,
                    discovery: reg.discovery.clone(),
                    last_used: None,
                    uses: HashMap::new(),
                });
                store::save(&store).await?;
                goto(Page::Main);
                return Ok(());
            };
        }
    });
    children.push(style_export::cont_button_row(style_export::ContButtonRowArgs { children: vec![button] }).root);
    children.push(err_slot);
    return style_export::cont_section(style_export::ContSectionArgs {
        title: "Register account".to_string(),
        children: children,
    }).root;
}

#[derive(Deserialize)]
struct StartLoginResult {
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    error: Option<String>,
    ok: bool,
    #[serde(default)]
    status: Option<u16>,
}
