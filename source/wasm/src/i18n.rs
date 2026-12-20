use {
    crate::{
        ext,
        msg,
    },
    js_sys::Reflect,
    wasm_bindgen::{
        JsCast,
        JsValue,
    },
};

pub fn i18n_message(key: &str, subs: &[&str]) -> String {
    let Ok(browser) = Reflect::get(&ext::global(), &JsValue::from_str("browser")) else {
        return String::new();
    };
    let Ok(i18n) = Reflect::get(&browser, &JsValue::from_str("i18n")) else {
        return String::new();
    };
    let Some(get_message) =
        Reflect::get(&i18n, &JsValue::from_str("getMessage"))
            .ok()
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok()) else {
            return String::new();
        };
    let subs_arr = js_sys::Array::new();
    for s in subs {
        subs_arr.push(&JsValue::from_str(s));
    }
    return get_message
        .call2(&i18n, &JsValue::from_str(key), &subs_arr)
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default();
}

pub fn i18n_plural(base: &str, count: usize, subs: &[&str]) -> String {
    let rules =
        js_sys::Intl::PluralRules::new(
            &js_sys::Array::of1(&JsValue::from_str(&msg::locale())),
            &js_sys::Object::new(),
        );
    let category = String::from(rules.select(count as f64));
    let out = i18n_message(&format!("{}__{}", base, category), subs);
    if !out.is_empty() {
        return out;
    }
    return i18n_message(&format!("{}__other", base), subs);
}
