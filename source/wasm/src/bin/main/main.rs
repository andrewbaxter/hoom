pub mod js;
pub mod popup;

use {
    hoom_wasm::{
        msg,
        store,
    },
    js::{
        button_async,
        el_async,
        el_slot,
        notice,
        style_export,
    },
    rooting::set_root,
    wasm_bindgen::JsCast,
};

fn main() {
    console_error_panic_hook::set_once();
    let path = gloo::utils::window().location().pathname().unwrap_or_default();
    if path.ends_with("/options.html") {
        fn show() {
            let body = style_export::cont_view_body(style_export::ContViewBodyArgs { children: vec![el_async(async {
                let store = store::load().await?;
                let mut out = vec![];
                if store.provider_accounts.is_empty() {
                    out.push(style_export::cont_section(style_export::ContSectionArgs {
                        title: msg::options_accounts_title(),
                        children: vec![notice(&msg::options_accounts_empty())],
                    }).root);
                } else {
                    let err_slot = el_slot();
                    let mut rows = vec![];
                    for account in &store.provider_accounts {
                        let row = style_export::cont_account_row(style_export::ContAccountRowArgs {
                            icon: account.icon_data_url.clone(),
                            name: account.label(),
                            detail: match account
                                .usage_by_container_id
                                .values()
                                .flat_map(|u| u.last_used_ms_by_rp_origin.keys())
                                .collect::<std::collections::HashSet<_>>()
                                .len() {
                                0 => account.issuer.clone(),
                                n => msg::options_account_used(&account.issuer, n),
                            },
                        });
                        button_async(&row.delete, &err_slot, {
                            let issuer = account.issuer.clone();
                            let account_id = account.account_id.clone();
                            move || {
                                let issuer = issuer.clone();
                                let account_id = account_id.clone();
                                return async move {
                                    let mut store = store::load().await?;
                                    store
                                        .provider_accounts
                                        .retain(|a| !(a.issuer == issuer && a.account_id == account_id));
                                    store::save(&store).await?;
                                    show();
                                    return Ok(());
                                };
                            }
                        });
                        rows.push(row.root);
                    }
                    out.push(style_export::cont_section(style_export::ContSectionArgs {
                        title: msg::options_accounts_title(),
                        children: vec![
                            style_export::cont_list(style_export::ContListArgs { children: rows }).root,
                            err_slot,
                        ],
                    }).root);
                }
                let checkbox = style_export::leaf_checkbox(style_export::LeafCheckboxArgs {
                    text: msg::options_registration_disabled(),
                    checked: store.registration_disabled,
                });
                let err_slot = el_slot();
                checkbox.input.ref_on("change", {
                    let input = checkbox.input.weak();
                    let err_slot = err_slot.weak();
                    move |_| {
                        let Some(input) = input.upgrade() else {
                            return;
                        };
                        let err_slot = err_slot.clone();
                        wasm_bindgen_futures::spawn_local(async move {
                            let res = async {
                                let mut store = store::load().await?;
                                store.registration_disabled =
                                    input.raw().dyn_into::<web_sys::HtmlInputElement>().unwrap().checked();
                                store::save(&store).await?;
                                return Ok(()) as Result<(), String>;
                            }.await;
                            if let Some(err_slot) = err_slot.upgrade() {
                                err_slot.ref_clear();
                                if let Err(e) = res {
                                    err_slot.ref_push(
                                        style_export::leaf_err_block(style_export::LeafErrBlockArgs { data: e }).root,
                                    );
                                }
                            }
                        });
                    }
                });
                out.push(style_export::cont_section(style_export::ContSectionArgs {
                    title: msg::options_settings_title(),
                    children: vec![checkbox.root, err_slot],
                }).root);
                return Ok(out) as Result<_, String>;
            })] }).root;
            set_root(vec![style_export::cont_root(style_export::ContRootArgs {
                popup: false,
                children: vec![body],
            }).root]);
            let document = gloo::utils::document();
            if let Some(root) = document.document_element() {
                _ = root.set_attribute("lang", &msg::locale());
            }
            document.set_title(&msg::options_title());
        }

        show();
    } else if path.ends_with("/blocked.html") {
        let params =
            web_sys::UrlSearchParams::new_with_str(
                &gloo::utils::window().location().search().unwrap_or_default(),
            ).unwrap();
        let param = |k: &str| params.get(k).unwrap_or_default();
        set_root(vec![style_export::cont_root(style_export::ContRootArgs {
            popup: false,
            children: vec![
                style_export::cont_view_body(
                    style_export::ContViewBodyArgs {
                        children: vec![style_export::cont_section(style_export::ContSectionArgs {
                            title: msg::blocked_title(),
                            children: vec![
                                notice(
                                    &msg::blocked_notice(
                                        &param("rp_origin"),
                                        &param("blocked_url"),
                                        &param("issuer"),
                                    ),
                                ),
                            ],
                        }).root],
                    },
                ).root,
            ],
        }).root]);
        let document = gloo::utils::document();
        if let Some(root) = document.document_element() {
            _ = root.set_attribute("lang", &msg::locale());
        }
        document.set_title(&msg::blocked_title());
    } else {
        popup::show();
    }
}
