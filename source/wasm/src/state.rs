use {
    crate::{
        js::style_export,
        page_main,
        page_manage,
    },
    rooting::set_root,
};

pub fn goto(page: Page) {
    let body;
    let popup;
    match page {
        Page::Main => {
            body = page_main::build();
            popup = true;
        },
        Page::Manage => {
            body = page_manage::build();
            popup = false;
        },
    }
    set_root(vec![style_export::cont_root(style_export::ContRootArgs {
        popup: popup,
        children: vec![body],
    }).root]);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Main,
    Manage,
}
