//! AI 탭: 말하면 AI가 탭 구조를 바꾸자고 해요. 확인하고 "적용"을 눌러야 바뀌어요.
//!
//! AI가 보낸 것은 앱 안에서 바로 실행하지 않아요. 탭 구조는 검사한 데이터로만 쓰고,
//! AI가 짠 화면(HTML)은 sandbox.html의 격리된 틀에서만 돌아요 (API 키를 볼 수 없어요).

use crate::ai;
use crate::config::{self, Tab, BUILTIN};
use crate::dom::{self, esc};
use crate::store::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::cell::RefCell;
use wasm_bindgen::JsCast;

#[derive(Clone, Serialize, Deserialize)]
struct Msg {
    me: bool,
    text: String,
}

#[derive(Clone)]
struct Proposal {
    tabs: Vec<Tab>,
    /// (탭 id, HTML)
    pages: Vec<(String, String)>,
}

#[derive(Default)]
struct State {
    proposal: Option<Proposal>,
    busy: bool,
    draft: String,
    error: String,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn chat() -> Vec<Msg> {
    serde_json::from_str(&dom::store_get("fg-chat", "[]")).unwrap_or_default()
}
fn push(me: bool, text: &str) {
    let mut c = chat();
    c.push(Msg { me, text: text.chars().take(2000).collect() });
    let extra = c.len().saturating_sub(20);
    c.drain(..extra);
    if let Ok(s) = serde_json::to_string(&c) {
        dom::store_set("fg-chat", &s);
    }
}

pub fn page_html(id: &str) -> String {
    dom::store_get(&format!("fg-page-{id}"), "")
}

const RULES: &str = "You edit the tab bar of a small Korean study web app. Reply with only JSON: \
{\"reply\":\"short answer in Korean\",\"tabs\":null} . If the user wants the tabs changed, set \"tabs\" to the COMPLETE new list in order: \
[{\"id\":\"...\",\"label\":\"...\",\"icon\":\"...\",\"html\":\"...\"}]. 1 to 5 tabs, label at most 6 characters. \
Built-in tab ids: \"words\" (vocabulary), \"math\" (math problems), \"ai\" (this chat, must always be included); never give them html. \
The settings button is fixed and is not a tab. Any other id (lowercase letters, digits, hyphen, at most 16) is a custom page that you write: \
\"html\" is a complete self-contained HTML document with inline CSS and JavaScript, Korean UI, mobile first (about 390px wide), \
background #f2f2f7, white cards with 10px radius, accent #0a7cff, no emoji. It runs in a sandbox with no network, no cookies and no localStorage. \
To keep data use window.store.get() (returns a string, maybe empty) and window.store.set(string). \
Omit \"html\" to keep a custom page as it is. \
icon is one of: words, math, ai, untitled, star, clock, note, game, calendar, heart. \
You cannot change how the built-in tabs work; say so if asked.";

fn prompt(history: &[Msg]) -> String {
    let now: Vec<Value> = config::load()
        .iter()
        .map(|t| {
            let mut v = json!({"id": t.id, "label": t.label, "icon": t.icon});
            let html = page_html(&t.id);
            if !BUILTIN.contains(&t.id.as_str()) && !html.is_empty() {
                v["html"] = json!(html);
            }
            v
        })
        .collect();
    let talk: String = history.iter().map(|m| format!("{}: {}\n", if m.me { "User" } else { "You" }, m.text)).collect();
    format!("{RULES}\n\nCurrent tabs: {}\n\nConversation:\n{talk}", Value::Array(now))
}

/// AI 답 → (말, 바꾸자는 구조)
fn parse(text: &str) -> Result<(String, Option<Proposal>), String> {
    let bad = || "AI 답을 읽지 못했어요. 다시 말해 주세요.".to_string();
    let (a, b) = (text.find('{').ok_or_else(bad)?, text.rfind('}').ok_or_else(bad)?);
    let v: Value = serde_json::from_str(text.get(a..=b).ok_or_else(bad)?).map_err(|_| bad())?;
    let reply = v["reply"].as_str().unwrap_or("").to_string();
    let Some(list) = v["tabs"].as_array() else { return Ok((reply, None)) };
    let mut pages = Vec::new();
    let mut tabs = Vec::new();
    for t in list {
        let tab: Tab = serde_json::from_value(t.clone()).map_err(|_| bad())?;
        if let Some(h) = t["html"].as_str().filter(|h| !h.is_empty() && !BUILTIN.contains(&tab.id.as_str())) {
            if h.len() > 200_000 {
                return Err("화면 코드가 너무 커요. 더 간단하게 해 달라고 해 주세요.".into());
            }
            pages.push((tab.id.clone(), h.to_string()));
        }
        tabs.push(tab);
    }
    let tabs = config::check(tabs)?;
    Ok((reply, Some(Proposal { tabs, pages })))
}

pub fn render() {
    if !dom::screen_is("ai") {
        return;
    }
    let mut h = String::new();
    let msgs = chat();
    if msgs.is_empty() {
        h += r#"<div class="card pad"><p class="eyebrow">말로 바꿔요</p><h2 class="card-title">탭을 어떻게 바꿀까요?</h2><p class="card-body">예: "무제를 빼고 뽀모도로 타이머 탭을 만들어 줘", "수학을 맨 앞으로"</p></div>"#;
    }
    h += r#"<div class="chat">"#;
    for m in &msgs {
        h += &format!(r#"<p class="bubble{}">{}</p>"#, if m.me { " me" } else { "" }, esc(&m.text));
    }
    h += "</div>";
    STATE.with(|s| {
        let s = s.borrow();
        if let Some(p) = &s.proposal {
            let names: Vec<String> = p.tabs.iter().map(|t| esc(&t.label)).collect();
            let code = if p.pages.is_empty() { String::new() } else { format!(r#"<p class="meta">새로 짠 화면 {}개</p>"#, p.pages.len()) };
            h += &format!(r#"<div class="card pad"><p class="eyebrow">이렇게 바꿀까요?</p><h2 class="card-title">{}</h2>{code}<div class="stack inner"><button type="button" class="btn primary" data-act="a-apply">적용하기</button><button type="button" class="btn" data-act="a-cancel">그만두기</button></div></div>"#, names.join(" · "));
        }
        if s.busy {
            h += r#"<div class="card pad center"><span class="ring"></span><p class="card-body">만들고 있어요</p></div>"#;
        }
        if !s.error.is_empty() {
            h += &format!(r#"<p class="err card-err" role="alert">{}</p>"#, esc(&s.error));
        }
        h += &format!(
            r#"<form id="a-say" class="card form-card" autocomplete="off"><label class="field">하고 싶은 말<textarea data-f="say" id="a-in" rows="2" placeholder="탭을 어떻게 바꿀지 말해요">{}</textarea></label><button type="submit" class="btn primary"{}>보내기</button></form>"#,
            esc(&s.draft),
            if s.busy { " disabled" } else { "" }
        );
    });
    h += r#"<div class="stack"><button type="button" class="btn" data-act="a-reset">처음 탭 구조로</button></div>"#;
    dom::set_html("ai-root", &h);
}

pub fn draft(v: &str) {
    STATE.with(|s| s.borrow_mut().draft = v.into());
}

pub fn send() {
    let text = STATE.with(|s| s.borrow().draft.trim().to_string());
    if text.is_empty() || STATE.with(|s| s.borrow().busy) {
        return;
    }
    let set = Settings::load();
    let p = set.provider();
    let (key, model) = (set.ai(p).key.clone(), set.math_model(p));
    if key.is_empty() {
        STATE.with(|s| s.borrow_mut().error = format!("설정에서 {} API 키를 먼저 넣어 주세요.", p.name()));
        return render();
    }
    push(true, &text);
    let ask = prompt(&chat());
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.busy = true;
        s.draft.clear();
        s.error.clear();
        s.proposal = None;
    });
    render();
    wasm_bindgen_futures::spawn_local(async move {
        let got = ai::ask(p, &key, &model, &ask, &[]).await.and_then(|t| parse(&t));
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.busy = false;
            match got {
                Ok((reply, proposal)) => {
                    if !reply.is_empty() {
                        push(false, &reply);
                    }
                    s.proposal = proposal;
                }
                Err(e) => s.error = e,
            }
        });
        render();
    });
}

/// 새 구조는 다시 열어서 보여줘요 (AI 탭으로 돌아와요)
fn reload_with(tabs: &[Tab]) {
    match config::save(tabs) {
        Ok(()) => {
            dom::store_set("fg-open", "ai");
            if let Some(w) = web_sys::window() {
                let _ = w.location().reload();
            }
        }
        Err(e) => {
            STATE.with(|s| s.borrow_mut().error = e);
            render();
        }
    }
}

pub fn act(name: &str) {
    match name {
        "a-cancel" => {
            STATE.with(|s| s.borrow_mut().proposal = None);
            render();
        }
        "a-apply" => {
            let Some(p) = STATE.with(|s| s.borrow().proposal.clone()) else { return };
            for (id, html) in &p.pages {
                dom::store_set(&format!("fg-page-{id}"), html);
                if page_html(id) != *html {
                    STATE.with(|s| s.borrow_mut().error = "저장 공간이 모자라요.".into());
                    return render();
                }
            }
            reload_with(&p.tabs);
        }
        "a-reset" => {
            if web_sys::window().and_then(|w| w.confirm_with_message("탭을 처음 구조로 되돌릴까요?").ok()).unwrap_or(false) {
                reload_with(&config::default_tabs());
            }
        }
        _ => {}
    }
}

/* ---------- AI가 만든 화면 ---------- */

/// 처음 열 때 격리된 틀을 만들어요
pub fn open_page(id: &str) {
    if page_html(id).is_empty() {
        return;
    }
    let Some(screen) = dom::by_id(&format!("sc-{id}")) else { return };
    if screen.query_selector("iframe").ok().flatten().is_some() {
        return;
    }
    let Ok(el) = dom::doc().create_element("iframe") else { return };
    let f: web_sys::HtmlIFrameElement = el.unchecked_into();
    f.set_class_name("page-frame");
    let _ = f.set_attribute("sandbox", "allow-scripts");
    let _ = f.set_attribute("data-page", id);
    let _ = f.set_attribute("title", "AI가 만든 화면");
    let (frame, id) = (f.clone(), id.to_string());
    dom::on(&f, "load", move |_| {
        let Some(win) = frame.content_window() else { return };
        let data = dom::store_get(&format!("fg-data-{id}"), "");
        let msg = dom::obj(&[("html", page_html(&id).into()), ("data", data.into())]);
        // 격리된 틀은 출처가 없어서 "*"로 보내요. 비밀은 담지 않아요
        let _ = win.post_message(&msg, "*");
    });
    f.set_src("sandbox.html");
    let _ = screen.append_child(&f);
}

/// 틀에서 온 저장 요청: 보낸 틀의 칸에만 써요
pub fn message(e: &web_sys::MessageEvent) {
    let Some(app) = dom::app_el() else { return };
    let Some(data) = js_sys::Reflect::get(&e.data(), &"fgStore".into()).ok().and_then(|v| v.as_string()) else { return };
    if data.len() > 100_000 {
        return;
    }
    for f in dom::qsa(&app, "iframe.page-frame") {
        let Ok(f) = f.dyn_into::<web_sys::HtmlIFrameElement>() else { continue };
        let from = e.source().map(wasm_bindgen::JsValue::from);
        if f.content_window().map(wasm_bindgen::JsValue::from) == from {
            if let Some(id) = f.get_attribute("data-page") {
                dom::store_set(&format!("fg-data-{id}"), &data);
            }
        }
    }
}
