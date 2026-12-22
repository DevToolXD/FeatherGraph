//! 앱 틀: 탭 바를 켜고, 탭에 맞는 화면을 보이고, 누름·입력을 나눠 줘요.

use crate::{assistant, config, dom, math, settings, tabbar, words};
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
        "math" => math::render(),
        "ai" => assistant::render(),
        "settings" => settings::render(),
        other => assistant::open_page(other),
    }
}

/// 저장된 탭 구조대로 알약의 버튼과, 없는 화면을 만들어요. 처음 열 탭을 돌려줘요
fn build_tabs(app: &web_sys::HtmlElement, nav: &web_sys::HtmlElement) -> String {
    let tabs = config::load();
    let wanted = dom::store_get("fg-open", "");
    dom::store_set("fg-open", "");
    let first = tabs.iter().find(|t| t.id == wanted).unwrap_or(&tabs[0]).id.clone();
    let _ = nav.style().set_property("--tabs", &tabs.len().to_string());
    let side = nav.query_selector(".tab-account").ok().flatten();
    for t in &tabs {
        let current = if t.id == first { r#" aria-current="page""# } else { "" };
        let button = format!(
            r#"<button type="button" class="tab" data-tab="{id}" data-icon="{icon}" data-group="main"{current}><span class="tab-icon"></span><span class="tab-label">{label}</span></button>"#,
            id = t.id,
            icon = t.icon,
            label = dom::esc(&t.label),
        );
        if let Some(side) = &side {
            let _ = side.insert_adjacent_html("beforebegin", &button);
        }
        if dom::by_id(&format!("sc-{}", t.id)).is_none() {
            let html = format!(
                r#"<section class="screen" id="sc-{id}" data-screen="{id}" aria-label="{label}"><div class="large-title"><h1>{label}</h1></div></section>"#,
                id = t.id,
                label = dom::esc(&t.label),
            );
            if let Ok(Some(main)) = app.query_selector(".screens") {
                let _ = main.insert_adjacent_html("beforeend", &html);
            }
        }
    }
    first
}

pub fn start() {
    let Some(app) = dom::app_el() else { return };
    let Some(nav) = dom::doc().query_selector(".tabbar").ok().flatten().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    let first = build_tabs(&app, &nav);
    let gl_off = web_sys::window().and_then(|w| w.location().search().ok()).is_some_and(|s| s.contains("gl=off"));
    // 뒤 화면 사진(backdrop)은 쓰지 않아요: 막대 유리는 바탕색으로 그려요
    let bar = tabbar::create(nav.clone(), JsValue::NULL, app.clone(), !gl_off);
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("tabbar"), &bar);
    dom::on(&nav, "tabchange", |e| open_tab(&tab_of(&e)));
    // 이미 선택된 단어 탭을 다시 누르면 처음 화면으로
    dom::on(&nav, "tabreselect", |e| {
        if dom::by_id("back").is_some_and(|b| !b.hidden()) {
            match tab_of(&e).as_str() {
                "words" => words::back(),
                "math" => math::back(),
                _ => {}
            }
        }
    });

    dom::on(&app, "click", |e| {
        let Some(el) = target(&e).and_then(|t| t.closest("[data-act]").ok().flatten()) else { return };
        let name = el.get_attribute("data-act").unwrap_or_default();
        let arg = el.get_attribute("data-arg").unwrap_or_default();
        match name.as_str() {
            "back" if dom::screen_is("math") => math::back(),
            "back" => words::back(),
            m if m.starts_with("m-") => math::act(m, &arg),
            m if m.starts_with("a-") => assistant::act(m),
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
            "grade" | "request" => math::form(&f, &v),
            "say" => assistant::draft(&v),
            "key" | "model" | "math" => settings::input(&f, &el.get_attribute("data-p").unwrap_or_default(), &v),
            "word" | "meaning" => words::edit(&f, el.get_attribute("data-i").and_then(|i| i.parse().ok()).unwrap_or(usize::MAX), &v),
            _ => {}
        }
    });
    dom::on(&app, "change", |e| {
        let Some(el) = target(&e) else { return };
        match el.get_attribute("data-f").as_deref() {
            Some("pick") => settings::pick(&el.get_attribute("data-p").unwrap_or_default(), &el.get_attribute("data-to").unwrap_or_default(), &dom::value(&el)),
            Some("grade") => math::form("grade", &dom::value(&el)),
            Some(kind @ ("mphoto" | "photo")) => {
                let math_photo = kind == "mphoto";
                let into = el.closest("[data-into]").ok().flatten().and_then(|c| c.get_attribute("data-into")).and_then(|v| v.parse().ok());
                let Ok(input) = el.dyn_into::<web_sys::HtmlInputElement>() else { return };
                let files = input.files().map(|l| (0..l.length().min(5)).filter_map(|i| l.get(i)).collect()).unwrap_or_default();
                input.set_value("");
                if math_photo {
                    math::photos(files);
                } else {
                    words::photos(files, into);
                }
            }
            _ => {}
        }
    });
    dom::on(&app, "submit", |e| {
        e.prevent_default();
        match target(&e).map(|t| t.id()).as_deref() {
            Some("answer") => words::submit(),
            Some("m-answer") => math::submit(),
            Some("a-say") => assistant::send(),
            _ => {}
        }
    });
    // 글을 쓰는 동안(자판이 올라오면) 탭 바는 숨겨요
    for (ev, typing) in [("focusin", true), ("focusout", false)] {
        dom::on(&app, ev, move |e| {
            let text = target(&e).is_some_and(|t| t.matches("input:not([type=file]), textarea").unwrap_or(false));
            if let Some(a) = dom::app_el() {
                let _ = a.class_list().toggle_with_force("typing", typing && text);
            }
        });
    }
    if let Some(w) = web_sys::window() {
        dom::on(&w, "message", |e| assistant::message(e.unchecked_ref()));
    }
    words::render();
    open_tab(&first);
}
