pub mod ext;
pub mod js;
pub mod page_main;
pub mod page_manage;
pub mod state;
pub mod store;

pub fn start() {
    console_error_panic_hook::set_once();
    let path = gloo::utils::window().location().pathname().unwrap_or_default();
    if path.ends_with("/options.html") {
        state::goto(state::Page::Manage);
    } else {
        state::goto(state::Page::Main);
    }
}
