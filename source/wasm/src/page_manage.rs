use {
    crate::{
        js::{
            button_async,
            el_async,
            el_slot,
            style_export,
        },
        page_main,
        state::{
            Page,
            goto,
        },
        store::{
            StoredAccount,
            self,
        },
    },
    hoom_protocol::known,
    rooting::El,
    std::collections::HashMap,
    wasm_bindgen::JsCast,
    web_sys::{
        HtmlInputElement,
        HtmlSelectElement,
    },
};

pub fn build() -> El {
    return style_export::cont_page(style_export::ContPageArgs {
        title: "hoom: registered accounts".to_string(),
        menu: vec![],
        children: vec![el_async(async {
            let store = store::load().await?;
            let mut out = vec![];
            if store.accounts.is_empty() {
                out.push(style_export::cont_section(style_export::ContSectionArgs {
                    title: "Accounts".to_string(),
                    children: vec![
                        style_export::leaf_notice(
                            style_export::LeafNoticeArgs {
                                text: "No registered accounts. Sign in at an identity provider that supports hoom, then open hoom there to register, or register at a known provider below.".to_string(),
                            },
                        ).root,
                    ],
                }).root);
            } else {
                let err_slot = el_slot();
                let mut rows = vec![];
                for account in &store.accounts {
                    let row = style_export::cont_account_row(style_export::ContAccountRowArgs {
                        icon: account.icon.clone(),
                        name: account.display_name(),
                        detail: format!("{}{}", account.provider, match account.uses.len() {
                            0 => String::new(),
                            1 => " · used on 1 site".to_string(),
                            n => format!(" · used on {} sites", n),
                        }),
                    });
                    button_async(&row.delete, &err_slot, {
                        let provider = account.provider.clone();
                        let account = account.account.clone();
                        move || {
                            let provider = provider.clone();
                            let account = account.clone();
                            return async move {
                                let mut store = store::load().await?;
                                store.remove(&provider, &account);
                                store::save(&store).await?;
                                goto(Page::Manage);
                                return Ok(());
                            };
                        }
                    });
                    rows.push(row.root);
                }
                out.push(style_export::cont_section(style_export::ContSectionArgs {
                    title: "Accounts".to_string(),
                    children: vec![
                        style_export::cont_list(style_export::ContListArgs { children: rows }).root,
                        err_slot,
                    ],
                }).root);
            }
            out.push({
                let providers = known::all();
                let select =
                    style_export::leaf_select(
                        style_export::LeafSelectArgs {
                            options: providers.iter().map(|p| format!("{} ({})", p.name, p.origin)).collect(),
                        },
                    ).root;
                let input = style_export::leaf_input(style_export::LeafInputArgs {
                    placeholder: providers.first().map(|p| p.account_hint.clone()).unwrap_or_default(),
                    value: String::new(),
                }).root;
                select.ref_on("change", {
                    let select = select.weak();
                    let input = input.weak();
                    move |_| {
                        let (Some(select), Some(input)) = (select.upgrade(), input.upgrade()) else {
                            return;
                        };
                        let i = select.raw().dyn_into::<HtmlSelectElement>().unwrap().selected_index();
                        if let Some(p) = usize::try_from(i).ok().and_then(|i| providers.get(i)) {
                            input.raw().dyn_into::<HtmlInputElement>().unwrap().set_placeholder(&p.account_hint);
                        }
                    }
                });
                let button = style_export::leaf_button(style_export::LeafButtonArgs {
                    text: "Add account".to_string(),
                    primary: true,
                }).root;
                let err_slot = el_slot();
                button_async(&button, &err_slot, {
                    let select = select.weak();
                    let input = input.weak();
                    move || {
                        let select = select.upgrade();
                        let input = input.upgrade();
                        return async move {
                            let (Some(select), Some(input)) = (select, input) else {
                                return Ok(());
                            };
                            let i = select.raw().dyn_into::<HtmlSelectElement>().unwrap().selected_index();
                            let Some(p) = usize::try_from(i).ok().and_then(|i| providers.get(i)) else {
                                return Err("Choose a provider".to_string());
                            };
                            let account =
                                input.raw().dyn_into::<HtmlInputElement>().unwrap().value().trim().to_string();
                            if account.is_empty() {
                                return Err(format!("Enter the account ({})", p.account_hint));
                            }
                            let icon = page_main::fetch_icon(&format!("{}/favicon.ico", p.origin)).await;
                            let mut store = store::load().await?;
                            store.upsert(StoredAccount {
                                provider: p.origin.clone(),
                                account: account,
                                name: None,
                                icon: icon,
                                discovery: None,
                                last_used: None,
                                uses: HashMap::new(),
                            });
                            store::save(&store).await?;
                            goto(Page::Manage);
                            return Ok(());
                        };
                    }
                });
                style_export::cont_section(style_export::ContSectionArgs {
                    title: "Register by hand".to_string(),
                    children: vec![
                        style_export::leaf_notice(
                            style_export::LeafNoticeArgs {
                                text: "These providers don't publish hoom tags yet. Pick one and enter the account you sign in with there; it's only used as a login hint, the provider still asks you to sign in.".to_string(),
                            },
                        ).root,
                        select,
                        input,
                        style_export::cont_button_row(
                            style_export::ContButtonRowArgs { children: vec![button] },
                        ).root,
                        err_slot,
                    ],
                }).root
            });
            return Ok(out) as Result<_, String>;
        })],
    }).root;
}
