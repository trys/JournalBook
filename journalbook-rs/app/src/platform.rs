//! Small platform shims: web vs. Tauri (desktop / iOS / Android).

use js_sys::{Array, Function, Object, Promise, Reflect};
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// `window.__TAURI__.core.invoke` when running inside the Tauri shell.
fn tauri_invoke() -> Option<Function> {
    let w: JsValue = window().into();
    let tauri = Reflect::get(&w, &"__TAURI__".into()).ok().filter(|v| v.is_object())?;
    let core = Reflect::get(&tauri, &"core".into()).ok().filter(|v| v.is_object())?;
    Reflect::get(&core, &"invoke".into()).ok()?.dyn_into::<Function>().ok()
}

pub fn is_tauri() -> bool {
    tauri_invoke().is_some()
}

/// Save a backup file. In Tauri this writes to the user's Downloads (desktop)
/// or Documents (mobile) folder and returns the path; on the web it triggers
/// a regular browser download.
pub async fn save_text_file(name: &str, contents: &str) -> Result<String, String> {
    if let Some(invoke) = tauri_invoke() {
        let args = Object::new();
        let _ = Reflect::set(&args, &"name".into(), &name.into());
        let _ = Reflect::set(&args, &"contents".into(), &contents.into());
        let promise: Promise = invoke
            .call2(&JsValue::NULL, &"save_backup".into(), &args)
            .map_err(|e| format!("{e:?}"))?
            .dyn_into()
            .map_err(|_| "invoke did not return a promise".to_string())?;
        let path = JsFuture::from(promise).await.map_err(|e| e.as_string().unwrap_or(format!("{e:?}")))?;
        return Ok(path.as_string().unwrap_or_default());
    }
    browser_download(name, contents)?;
    Ok(name.to_string())
}

fn browser_download(name: &str, contents: &str) -> Result<(), String> {
    let err = |e: JsValue| format!("{e:?}");
    let parts = Array::of1(&JsValue::from_str(contents));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("application/json;charset=utf-8");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts).map_err(err)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(err)?;
    let a: web_sys::HtmlAnchorElement = document().create_element("a").map_err(err)?.unchecked_into();
    a.set_href(&url);
    a.set_download(name);
    a.click();
    set_timeout(move || { let _ = web_sys::Url::revoke_object_url(&url); }, std::time::Duration::from_secs(2));
    Ok(())
}

/// Read the first file picked in an `<input type=file>`.
pub async fn read_picked_file(input: &web_sys::HtmlInputElement) -> Result<String, String> {
    let file = input.files().and_then(|f| f.get(0)).ok_or("No file selected")?;
    let text = JsFuture::from(file.text()).await.map_err(|e| format!("{e:?}"))?;
    text.as_string().ok_or_else(|| "File is not text".into())
}

pub fn media_matches(query: &str) -> bool {
    window().match_media(query).ok().flatten().is_some_and(|m| m.matches())
}
