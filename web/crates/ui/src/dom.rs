//! 작은 DOM 도우미 (탭 바가 쓰는 것만).
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

pub fn doc() -> web_sys::Document {
    web_sys::window().and_then(|w| w.document()).expect("document")
}
/// 선택자로 모두 찾기
pub fn qsa(root: &web_sys::Element, sel: &str) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = root.query_selector_all(sel) else { return Vec::new() };
    (0..list.length()).filter_map(|i| list.item(i)?.dyn_into().ok()).collect()
}
/// 앱 틀 (.app)
pub fn app_el() -> Option<web_sys::HtmlElement> {
    doc().query_selector(".app").ok().flatten()?.dyn_into().ok()
}
pub fn by_id(id: &str) -> Option<web_sys::HtmlElement> {
    doc().get_element_by_id(id)?.dyn_into().ok()
}
pub fn set_html(id: &str, html: &str) {
    if let Some(e) = by_id(id) {
        e.set_inner_html(html);
    }
}
pub fn set_text(id: &str, t: &str) {
    if let Some(e) = by_id(id) {
        e.set_text_content(Some(t));
    }
}
pub fn set_hidden(id: &str, hidden: bool) {
    if let Some(e) = by_id(id) {
        e.set_hidden(hidden);
    }
}
pub fn focus(id: &str) {
    if let Some(e) = by_id(id) {
        let _ = e.focus();
    }
}
pub fn scroll_top(id: &str) {
    if let Some(e) = by_id(id) {
        e.set_scroll_top(0);
    }
}
/// 지금 보이는 화면인지
pub fn screen_is(name: &str) -> bool {
    app_el().and_then(|a| a.get_attribute("data-screen")).as_deref() == Some(name)
}
/// 입력칸·고르기 칸의 값
pub fn value(e: &web_sys::Element) -> String {
    js_sys::Reflect::get(e, &JsValue::from_str("value")).ok().and_then(|v| v.as_string()).unwrap_or_default()
}
pub fn set_value(e: &web_sys::Element, v: &str) {
    let _ = js_sys::Reflect::set(e, &JsValue::from_str("value"), &JsValue::from_str(v));
}
/// HTML에 넣기 전에 (사용자 글과 AI 글은 반드시 거쳐요)
pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}
/// 이벤트 연결. 화면을 다시 그리는 중에 같은 이벤트가 겹쳐 올 수 있어서(change 등) Fn으로 받아요
pub fn on(target: &web_sys::EventTarget, ev: &str, f: impl Fn(web_sys::Event) + 'static) {
    let c = Closure::<dyn Fn(web_sys::Event)>::new(f);
    let _ = target.add_event_listener_with_callback(ev, c.as_ref().unchecked_ref());
    c.forget();
}
pub fn obj(pairs: &[(&str, JsValue)]) -> JsValue {
    let o = js_sys::Object::new();
    for (k, v) in pairs {
        let _ = js_sys::Reflect::set(&o, &JsValue::from_str(k), v);
    }
    o.into()
}
/// 이 기기 저장소에서 읽기 (못 읽으면 기본값)
pub fn store_get(k: &str, d: &str) -> String {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(k).ok().flatten())
        .unwrap_or_else(|| d.to_string())
}
/// 이 기기 저장소에 쓰기 (못 써도 괜찮아요)
pub fn store_set(k: &str, v: &str) {
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item(k, v);
    }
}
/// 잠깐 기다리기
pub async fn sleep(ms: i32) {
    let p = js_sys::Promise::new(&mut |res, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&res, ms.max(0));
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(p).await;
}
/// 짧게 진동 (지원하는 기기만)
pub fn vibrate(ms: u32) {
    if let Some(n) = web_sys::window().map(|w| w.navigator()) {
        if let Ok(f) = js_sys::Reflect::get(&n, &JsValue::from_str("vibrate")).and_then(|f| f.dyn_into::<js_sys::Function>()) {
            let _ = f.call1(&n, &JsValue::from(ms));
        }
    }
}
