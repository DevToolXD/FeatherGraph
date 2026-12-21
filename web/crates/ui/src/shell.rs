//! 앱 틀: 탭 바를 켜고, 고른 탭에 맞춰 화면 제목만 바꿔요. (탭은 아직 모두 무제예요)
use crate::{dom, tabbar};
use wasm_bindgen::{JsCast, JsValue};

fn get(o: &JsValue, k: &str) -> JsValue {
    js_sys::Reflect::get(o, &JsValue::from_str(k)).unwrap_or(JsValue::UNDEFINED)
}

pub fn start() {
    let Some(app) = dom::app_el() else { return };
    let Some(nav) = dom::doc().query_selector(".tabbar").ok().flatten().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    let gl_off = web_sys::window().and_then(|w| w.location().search().ok()).is_some_and(|s| s.contains("gl=off"));
    // 뒤 화면 사진(backdrop)은 쓰지 않아요: 막대 유리는 바탕색으로 그려요
    let bar = tabbar::create(nav.clone(), JsValue::NULL, app.clone(), !gl_off);
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("tabbar"), &bar);
    dom::on(&nav, "tabchange", move |e| {
        let detail = get(&e, "detail");
        let tab = get(&get(&get(&detail, "tab"), "dataset"), "tab").as_string().unwrap_or_default();
        let title = if tab == "settings" { "설정" } else { "무제" };
        let _ = app.set_attribute("data-screen", &tab);
        if let Some(t) = dom::doc().get_element_by_id("title") {
            t.set_text_content(Some(title));
        }
    });
    tabbar::hint_once();
}
