use {
    js_sys::{
        JSON,
        Reflect,
    },
    serde::{
        Serialize,
        de::DeserializeOwned,
    },
    wasm_bindgen::{
        JsCast,
        JsValue,
    },
    wasm_bindgen_futures::JsFuture,
    web_sys::{
        Request,
        RequestInit,
        Response,
    },
};

pub async fn active_tab() -> Result<Tab, String> {
    let tabs = call(&["tabs", "query"], &[to_js(&serde_json::json!({
        "active": true,
        "currentWindow": true
    }))?]).await?;
    let tabs: Vec<serde_json::Value> = from_js(&tabs)?;
    let tab = tabs.into_iter().next().ok_or_else(|| "No active tab".to_string())?;
    let id = tab.get("id").and_then(|x| x.as_f64()).ok_or_else(|| "Active tab has no id".to_string())?;
    let url =
        tab
            .get("url")
            .and_then(|x| x.as_str())
            .ok_or_else(
                || "hoom can't see this tab's URL. On Firefox, check that the extension has been granted access to websites in its Permissions tab in about:addons.".to_string(),
            )?
            .to_string();
    return Ok(Tab {
        id: id,
        url: url,
    });
}

async fn call(path: &[&str], args: &[JsValue]) -> Result<JsValue, String> {
    let mut this = get(&js_sys::global(), "browser")?;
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

pub fn close_popup() {
    _ = gloo::utils::window().close();
}

pub async fn fetch_bytes(url: &str, max_size: usize) -> Result<FetchResult, String> {
    let init = RequestInit::new();
    init.set_method("GET");
    init.set_credentials(web_sys::RequestCredentials::Omit);
    let req = Request::new_with_str_and_init(url, &init).map_err(|e| js_err("Error building request", e))?;
    let resp =
        JsFuture::from(gloo::utils::window().fetch_with_request(&req))
            .await
            .map_err(|e| js_err(&format!("Error fetching [{}]", url), e))?
            .dyn_into::<Response>()
            .map_err(|_| "Fetch result isn't a response".to_string())?;
    if !resp.ok() {
        return Err(format!("Fetching [{}] returned status {}", url, resp.status()));
    }
    let content_type = resp.headers().get("content-type").ok().flatten();
    if let Some(len) =
        resp.headers().get("content-length").ok().flatten().and_then(|l| l.trim().parse::<usize>().ok()) {
        if len > max_size {
            return Err(format!("Response from [{}] is too large ({} bytes)", url, len));
        }
    }
    let buf =
        JsFuture::from(resp.array_buffer().map_err(|e| js_err("Error reading response", e))?)
            .await
            .map_err(|e| js_err("Error reading response", e))?;
    let body = js_sys::Uint8Array::new(&buf).to_vec();
    if body.len() > max_size {
        return Err(format!("Response from [{}] is too large ({} bytes)", url, body.len()));
    }
    return Ok(FetchResult {
        content_type: content_type,
        body: body,
    });
}

pub async fn fetch_json<R: DeserializeOwned>(url: &str) -> Result<R, String> {
    let res = fetch_bytes(url, 1024 * 1024).await?;
    return serde_json::from_slice(&res.body).map_err(|e| format!("Error parsing JSON from [{}]: {}", url, e));
}

pub struct FetchResult {
    pub body: Vec<u8>,
    pub content_type: Option<String>,
}

pub fn from_js<T: DeserializeOwned>(v: &JsValue) -> Result<T, String> {
    if v.is_undefined() {
        return Err("Got undefined, expected a value".to_string());
    }
    let text =
        JSON::stringify(v)
            .map_err(|e| js_err("Error converting from JS", e))?
            .as_string()
            .ok_or_else(|| "Error converting from JS: not stringifiable".to_string())?;
    return serde_json::from_str(&text).map_err(|e| format!("Error parsing [{}]: {}", text, e));
}

fn get(o: &JsValue, p: &str) -> Result<JsValue, String> {
    let v = Reflect::get(o, &JsValue::from(p)).map_err(|e| js_err(&format!("Error getting [{}]", p), e))?;
    if v.is_undefined() {
        return Err(format!("Missing property [{}]", p));
    }
    return Ok(v);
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

pub fn now_ms() -> f64 {
    return js_sys::Date::now();
}

pub async fn open_options_page() -> Result<(), String> {
    call(&["runtime", "openOptionsPage"], &[]).await?;
    return Ok(());
}

pub async fn open_tab(url: &str) -> Result<(), String> {
    call(&["tabs", "create"], &[to_js(&serde_json::json!({
        "url": url
    }))?]).await?;
    return Ok(());
}

pub async fn storage_get(key: &str) -> Result<Option<String>, String> {
    let res = call(&["storage", "local", "get"], &[JsValue::from(key)]).await?;
    let v = Reflect::get(&res, &JsValue::from(key)).map_err(|e| js_err("Error reading storage result", e))?;
    return Ok(v.as_string());
}

pub async fn storage_set(key: &str, value: &str) -> Result<(), String> {
    let o = js_sys::Object::new();
    Reflect::set(&o, &JsValue::from(key), &JsValue::from(value)).unwrap();
    call(&["storage", "local", "set"], &[o.into()]).await?;
    return Ok(());
}

#[derive(serde::Deserialize, Clone, Debug)]
pub struct Tab {
    pub id: f64,
    pub url: String,
}

pub async fn tab_navigate(tab: &Tab, url: &str) -> Result<(), String> {
    call(&["tabs", "update"], &[JsValue::from_f64(tab.id), to_js(&serde_json::json!({
        "url": url
    }))?]).await?;
    return Ok(());
}

pub async fn tab_send<T: Serialize, R: DeserializeOwned>(tab: &Tab, msg: &T) -> Result<R, String> {
    let res = call(&["tabs", "sendMessage"], &[JsValue::from_f64(tab.id), to_js(msg)?]).await?;
    return from_js(&res);
}

pub fn to_js<T: Serialize>(v: &T) -> Result<JsValue, String> {
    let text = serde_json::to_string(v).map_err(|e| format!("Error serializing: {}", e))?;
    return JSON::parse(&text).map_err(|e| js_err("Error converting to JS", e));
}
