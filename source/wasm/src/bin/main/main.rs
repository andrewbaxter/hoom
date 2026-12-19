pub mod js;
pub mod popup;
pub mod store;

use {
    hoom_wasm::msg,
    js::{
        button_async,
        el_async,
        el_slot,
        notice,
        style_export,
    },
    rooting::set_root,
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
                                0 => account.provider_origin.clone(),
                                n => msg::options_account_used(&account.provider_origin, n),
                            },
                        });
                        button_async(&row.delete, &err_slot, {
                            let provider_origin = account.provider_origin.clone();
                            let account_id = account.account_id.clone();
                            move || {
                                let provider_origin = provider_origin.clone();
                                let account_id = account_id.clone();
                                return async move {
                                    let mut store = store::load().await?;
                                    store
                                        .provider_accounts
                                        .retain(
                                            |a| !(a.provider_origin == provider_origin && a.account_id == account_id),
                                        );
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
    } else {
        popup::show();
    }
}
