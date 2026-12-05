use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

const STORE_RES: &str = "gen-test:resultados";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResultEntry {
    pub id: String,
    pub titulo: String,
    pub archivo: String,
    pub aciertos: usize,
    pub total: usize,
    pub pct: usize,
    pub fecha: String,
}

pub fn read_results() -> Vec<ResultEntry> {
    LocalStorage::get(STORE_RES).unwrap_or_default()
}

pub fn write_results(list: &[ResultEntry]) {
    let capped = &list[..list.len().min(200)];
    let _ = LocalStorage::set(STORE_RES, capped);
}

pub fn save_result(entry: ResultEntry) {
    let mut list = read_results();
    list.insert(0, entry);
    write_results(&list);
}

pub fn clear_results() {
    LocalStorage::delete(STORE_RES);
}

pub fn new_id() -> String {
    let mut id = base36(js_sys::Date::now() as u64);
    for _ in 0..5 {
        let n = (js_sys::Math::random() * 36.0) as usize;
        id.push(char::from(
            b"0123456789abcdefghijklmnopqrstuvwxyz"[n.min(35)],
        ));
    }
    id
}

fn base36(mut n: u64) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".into();
    }
    let mut buf = Vec::new();
    while n > 0 {
        buf.push(DIGITS[(n % 36) as usize]);
        n /= 36;
    }
    buf.reverse();
    String::from_utf8(buf).unwrap_or_default()
}

pub fn now_iso() -> String {
    js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_default()
}

pub fn fmt_date(iso: &str) -> String {
    let date = js_sys::Date::new(&JsValue::from_str(iso));
    if date.get_time().is_nan() {
        return String::new();
    }

    let opts = js_sys::Object::new();
    let set = |key: &str, value: &str| {
        let _ = js_sys::Reflect::set(
            &opts,
            &JsValue::from_str(key),
            &JsValue::from_str(value),
        );
    };
    set("day", "numeric");
    set("month", "short");
    set("year", "numeric");
    set("hour", "2-digit");
    set("minute", "2-digit");

    date.to_locale_string("es", &opts)
        .as_string()
        .unwrap_or_default()
}

pub fn export_results(list: &[ResultEntry]) {
    let json = serde_json::to_string_pretty(list).unwrap_or_default();

    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(&json));

    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("application/json");

    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Ok(element) = document.create_element("a") else {
        return;
    };
    let Ok(anchor) = element.dyn_into::<web_sys::HtmlAnchorElement>() else {
        return;
    };

    anchor.set_href(&url);
    anchor.set_download("resultados.json");
    anchor.click();

    let url_for_revoke = url.clone();
    let revoke = Closure::once(move || {
        let _ = web_sys::Url::revoke_object_url(&url_for_revoke);
    });
    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
        revoke.as_ref().unchecked_ref(),
        1000,
    );
    revoke.forget();
}
