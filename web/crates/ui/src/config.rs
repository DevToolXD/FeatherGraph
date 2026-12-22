//! 탭 구조: 쿠키에 저장해요. AI가 보낸 것도 여기서 검사한 뒤에만 써요.

use crate::dom;
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Tab {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub icon: String,
}

pub const ICONS: [&str; 10] = ["words", "math", "ai", "untitled", "star", "clock", "note", "game", "calendar", "heart"];
/// 알약에 들어가는 탭 수
pub const MAX: usize = 5;
/// 앱에 원래 있는 화면들 (나머지는 AI가 만드는 화면)
pub const BUILTIN: [&str; 3] = ["words", "math", "ai"];

fn tab(id: &str, label: &str, icon: &str) -> Tab {
    Tab { id: id.into(), label: label.into(), icon: icon.into() }
}
pub fn default_tabs() -> Vec<Tab> {
    vec![tab("words", "단어", "words"), tab("math", "수학", "math"), tab("ai", "AI", "ai"), tab("untitled4", "무제", "untitled")]
}

/// 쓸 수 있는 구조인지 검사하고 다듬어요. AI 탭은 꼭 있어야 해요 (되돌릴 수 있게)
pub fn check(mut tabs: Vec<Tab>) -> Result<Vec<Tab>, String> {
    if tabs.is_empty() || tabs.len() > MAX {
        return Err(format!("탭은 1개에서 {MAX}개까지예요."));
    }
    for i in 0..tabs.len() {
        let id = tabs[i].id.clone();
        let ok = (1..=16).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') && id != "settings";
        if !ok || tabs[..i].iter().any(|t| t.id == id) {
            return Err(format!("탭 이름표(id)가 잘못됐어요: {id}"));
        }
        let label: String = tabs[i].label.trim().chars().take(6).collect();
        if label.is_empty() {
            return Err("탭 이름이 비어 있어요.".into());
        }
        tabs[i].label = label;
        if !ICONS.contains(&tabs[i].icon.as_str()) {
            tabs[i].icon = "untitled".into();
        }
    }
    if !tabs.iter().any(|t| t.id == "ai") {
        return Err("AI 탭은 뺄 수 없어요.".into());
    }
    Ok(tabs)
}

const NAME: &str = "fg-tabs=";

fn html_doc() -> web_sys::HtmlDocument {
    dom::doc().unchecked_into()
}

pub fn load() -> Vec<Tab> {
    let all = html_doc().cookie().unwrap_or_default();
    all.split("; ")
        .find_map(|c| c.strip_prefix(NAME))
        .and_then(|v| js_sys::decode_uri_component(v).ok())
        .and_then(|v| serde_json::from_str::<Vec<Tab>>(&String::from(v)).ok())
        .and_then(|t| check(t).ok())
        .unwrap_or_else(default_tabs)
}

/// 이 사이트 경로에만 1년 동안 남겨요
pub fn save(tabs: &[Tab]) -> Result<(), String> {
    let fail = || "쿠키에 저장하지 못했어요. 브라우저에서 쿠키를 켜 주세요.".to_string();
    let json = serde_json::to_string(tabs).map_err(|_| fail())?;
    let loc = web_sys::window().ok_or_else(fail)?.location();
    let path = loc.pathname().unwrap_or_else(|_| "/".into());
    let dir = &path[..=path.rfind('/').unwrap_or(0)];
    let secure = if loc.protocol().is_ok_and(|p| p == "https:") { "; Secure" } else { "" };
    let value = String::from(js_sys::encode_uri_component(&json));
    let cookie = format!("{NAME}{value}; Path={dir}; Max-Age=31536000; SameSite=Strict{secure}");
    html_doc().set_cookie(&cookie).map_err(|_: JsValue| fail())?;
    if load() != tabs {
        return Err(fail());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_ai_tab_and_rejects_bad_ids() {
        assert!(check(default_tabs()).is_ok());
        assert!(check(vec![tab("words", "단어", "words")]).is_err());
        assert!(check(vec![tab("ai", "AI", "ai"), tab("ai", "둘", "ai")]).is_err());
        assert!(check(vec![tab("ai", "AI", "ai"), tab("a\"><x", "x", "")]).is_err());
        assert!(check(vec![tab("settings", "x", ""), tab("ai", "AI", "ai")]).is_err());
        let t = check(vec![tab("ai", "아주아주긴이름이에요", "nope")]).unwrap();
        assert_eq!(t[0].label.chars().count(), 6);
        assert_eq!(t[0].icon, "untitled");
    }
}
