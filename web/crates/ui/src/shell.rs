//! 앱 틀: 탭 바를 켜고, 탭에 맞는 화면을 보이고, 누름·입력을 나눠 줘요.

use crate::{dom, settings, tabbar, words};
use wasm_bindgen::{JsCast, JsValue};

fn get(o: &JsValue, k: &str) -> JsValue {
    js_sys::Reflect::get(o, &JsValue::from_str(k)).unwrap_or(JsValue::UNDEFINED)
}
fn tab_of(e: &web_sys::Event) -> String {
    get(&get(&get(&get(e, "detail"), "tab"), "dataset"), "tab").as_string().unwrap_or_default()
}
fn target(e: &web_sys::Event) -> Option<web_sys::Element> {
    e.target()?.dyn_into().ok()
}

fn open_tab(name: &str) {
    let Some(app) = dom::app_el() else { return };
    let _ = app.set_attribute("data-screen", name);
    for s in dom::qsa(&app, ".screen") {
        let on = s.get_attribute("data-screen").as_deref() == Some(name);
        let _ = s.class_list().toggle_with_force("is-active", on);
    }
    dom::set_hidden("back", true);
    match name {
        "words" => words::render(),
        "settings" => settings::render(),
        _ => {}
    }
}

pub fn start() {
    let Some(app) = dom::app_el() else { return };
    let Some(nav) = dom::doc().query_selector(".tabbar").ok().flatten().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    let gl_off = web_sys::window().and_then(|w| w.location().search().ok()).is_some_and(|s| s.contains("gl=off"));
    // 뒤 화면 사진(backdrop)은 쓰지 않아요: 막대 유리는 바탕색으로 그려요
    let bar = tabbar::create(nav.clone(), JsValue::NULL, app.clone(), !gl_off);
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("tabbar"), &bar);
    dom::on(&nav, "tabchange", |e| open_tab(&tab_of(&e)));
    // 이미 선택된 단어 탭을 다시 누르면 처음 화면으로
    dom::on(&nav, "tabreselect", |e| {
        if tab_of(&e) == "words" && dom::by_id("back").is_some_and(|b| !b.hidden()) {
            words::back();
        }
    });

    dom::on(&app, "click", |e| {
        let Some(el) = target(&e).and_then(|t| t.closest("[data-act]").ok().flatten()) else { return };
        let name = el.get_attribute("data-act").unwrap_or_default();
        let arg = el.get_attribute("data-arg").unwrap_or_default();
        match name.as_str() {
            "back" => words::back(),
            "provider" => settings::choose(&arg),
            "models" => settings::load_models(&arg),
            _ => words::act(&name, &arg),
        }
    });
    dom::on(&app, "input", |e| {
        let Some(el) = target(&e) else { return };
        let Some(f) = el.get_attribute("data-f") else { return };
        let v = dom::value(&el);
        match f.as_str() {
            "key" | "model" => settings::input(&f, &el.get_attribute("data-p").unwrap_or_default(), &v),
            "word" | "meaning" => words::edit(&f, el.get_attribute("data-i").and_then(|i| i.parse().ok()).unwrap_or(usize::MAX), &v),
            _ => {}
        }
    });
    dom::on(&app, "change", |e| {
        let Some(el) = target(&e) else { return };
        match el.get_attribute("data-f").as_deref() {
            Some("pick") => settings::pick(&el.get_attribute("data-p").unwrap_or_default(), &dom::value(&el)),
            Some("photo") => {
                let into = el.closest("[data-into]").ok().flatten().and_then(|c| c.get_attribute("data-into")).and_then(|v| v.parse().ok());
                let Ok(input) = el.dyn_into::<web_sys::HtmlInputElement>() else { return };
                let files = input.files().map(|l| (0..l.length().min(5)).filter_map(|i| l.get(i)).collect()).unwrap_or_default();
                input.set_value("");
                words::photos(files, into);
            }
            _ => {}
        }
    });
    dom::on(&app, "submit", |e| {
        e.prevent_default();
        words::submit();
    });
    // 글을 쓰는 동안(자판이 올라오면) 탭 바는 숨겨요
    for (ev, typing) in [("focusin", true), ("focusout", false)] {
        dom::on(&app, ev, move |e| {
            let text = target(&e).is_some_and(|t| t.matches("input:not([type=file])").unwrap_or(false));
            if let Some(a) = dom::app_el() {
                let _ = a.class_list().toggle_with_force("typing", typing && text);
            }
        });
    }
    words::render();
}
