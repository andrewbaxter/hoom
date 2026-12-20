use {
    gloo::utils::format::JsValueSerdeExt,
    js_sys::Reflect,
    serde::{
        Serialize,
        de::DeserializeOwned,
    },
    wasm_bindgen::{
        JsCast,
        JsValue,
        prelude::wasm_bindgen,
    },
    wasm_bindgen_futures::JsFuture,
};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = globalThis)]
    static GLOBAL_THIS: JsValue;
}

pub async fn browser_call(path: &[&str], args: &[JsValue]) -> Result<JsValue, String> {
    fn get(o: &JsValue, p: &str) -> Result<JsValue, String> {
        let v = Reflect::get(o, &JsValue::from(p)).map_err(|e| js_err(&format!("Error getting [{}]", p), e))?;
        if v.is_undefined() {
            return Err(format!("Missing property [{}]", p));
        }
        return Ok(v);
    }

    let mut this = get(&global(), "browser")?;
    let mut f = this.clone();
    for p in path {
        this = f;
        f = get(&this, p)?;
    }
    let f =
        f.dyn_into::<js_sys::Function>().map_err(|_| format!("[browser.{}] is not a function", path.join(".")))?;
    let args_arr = js_sys::Array::new();
    for a in args {
        args_arr.push(a);
    }
    let res =
        Reflect::apply(
            &f,
            &this,
            &args_arr,
        ).map_err(|e| js_err(&format!("Error calling browser.{}", path.join(".")), e))?;
    if let Some(p) = res.dyn_ref::<js_sys::Promise>() {
        return JsFuture::from(p.clone())
            .await
            .map_err(|e| js_err(&format!("Error in browser.{}", path.join(".")), e));
    }
    return Ok(res);
}

pub fn from_js<T: DeserializeOwned>(v: &JsValue) -> Result<T, String> {
    if v.is_undefined() {
        return Err("Got undefined, expected a value".to_string());
    }
    return v.into_serde().map_err(|e| format!("Error converting from JS: {}", e));
}

pub fn global() -> JsValue {
    return GLOBAL_THIS.with(JsValue::clone);
}

pub fn js_err(prefix: &str, e: JsValue) -> String {
    let detail;
    if let Some(s) = e.as_string() {
        detail = s;
    } else if let Some(err) = e.dyn_ref::<js_sys::Error>() {
        detail = String::from(err.message());
    } else {
        detail = format!("{:?}", e);
    }
    return format!("{}: {}", prefix, detail);
}

pub fn server_resp_to_js(resp: &[u8]) -> JsValue {
    return js_sys::JSON::parse(&String::from_utf8_lossy(resp)).unwrap_or(JsValue::NULL);
}

pub fn to_js<T: Serialize>(v: &T) -> Result<JsValue, String> {
    return JsValue::from_serde(v).map_err(|e| format!("Error serializing: {}", e));
}
