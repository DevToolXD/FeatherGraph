//! 사진 속 낱말 읽기: Gemini, Claude, GPT를 브라우저에서 바로 불러요.
//! API 키는 이 기기에 저장하고 그 회사 서버에만 보내요.

use crate::store::Word;
use serde_json::{json, Value};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

#[derive(Clone, Copy, PartialEq)]
pub enum Provider {
    Gemini,
    Claude,
    Gpt,
}

impl Provider {
    pub const ALL: [Provider; 3] = [Provider::Gemini, Provider::Claude, Provider::Gpt];
    pub fn id(self) -> &'static str {
        match self {
            Provider::Gemini => "gemini",
            Provider::Claude => "claude",
            Provider::Gpt => "gpt",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Provider::Gemini => "Gemini",
            Provider::Claude => "Claude",
            Provider::Gpt => "GPT",
        }
    }
    pub fn from_id(s: &str) -> Provider {
        Provider::ALL.into_iter().find(|p| p.id() == s).unwrap_or(Provider::Gemini)
    }
    pub fn default_model(self) -> &'static str {
        match self {
            Provider::Gemini => "gemini-3.8-flash",
            Provider::Claude => "claude-opus-5-6",
            Provider::Gpt => "gpt-6.2-sol",
        }
    }
    pub fn default_math_model(self) -> &'static str {
        match self {
            Provider::Claude => "claude-sonnet-5-6",
            _ => self.default_model(),
        }
    }
}

const PROMPT: &str = "These photos show a vocabulary list or a page of text to study. Extract the vocabulary words to memorize. \
If it is a word list, take every entry in order. If it is running text, pick the words a learner should study. \
For each, give the word exactly spelled (dictionary form) and its Korean meaning. Use the meaning printed in the photo if there is one, \
otherwise write a short Korean meaning. Separate several meanings with commas. \
Reply with only JSON in this shape: {\"words\":[{\"word\":\"apple\",\"meaning\":\"사과\"}]}";

/// AI가 보낸 글에서 낱말 목록만 꺼내요 (```json 울타리가 있어도 돼요)
pub fn parse_words(text: &str) -> Result<Vec<Word>, String> {
    let bad = || "AI 답에서 단어를 읽지 못했어요. 다시 해 주세요.".to_string();
    let (a, b) = (text.find('{').ok_or_else(bad)?, text.rfind('}').ok_or_else(bad)?);
    let v: Value = serde_json::from_str(text.get(a..=b).ok_or_else(bad)?).map_err(|_| bad())?;
    let list: Vec<Word> = v["words"]
        .as_array()
        .ok_or_else(bad)?
        .iter()
        .filter_map(|w| {
            let word = w["word"].as_str()?.trim();
            let meaning = w["meaning"].as_str()?.trim();
            (!word.is_empty() && !meaning.is_empty()).then(|| Word { word: word.into(), meaning: meaning.into() })
        })
        .collect();
    if list.is_empty() {
        return Err("사진에서 단어를 찾지 못했어요. 글자가 잘 보이게 다시 찍어 주세요.".into());
    }
    Ok(list)
}

async fn call(method: &str, url: &str, headers: &[(&str, &str)], body: Option<String>) -> Result<Value, String> {
    let net = |_: JsValue| "인터넷 연결을 확인해 주세요.".to_string();
    let init = web_sys::RequestInit::new();
    init.set_method(method);
    let h = web_sys::Headers::new().map_err(net)?;
    for (k, v) in headers {
        h.set(k, v).map_err(|_| "API 키에 쓸 수 없는 글자가 있어요.".to_string())?;
    }
    init.set_headers(&h);
    if let Some(b) = body {
        init.set_body(&JsValue::from_str(&b));
    }
    let req = web_sys::Request::new_with_str_and_init(url, &init).map_err(net)?;
    let win = web_sys::window().ok_or("창이 없어요")?;
    let res: web_sys::Response = JsFuture::from(win.fetch_with_request(&req)).await.map_err(net)?.unchecked_into();
    let text = JsFuture::from(res.text().map_err(net)?).await.map_err(net)?.as_string().unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if !res.ok() {
        let why = v["error"]["message"].as_str().unwrap_or("").to_string();
        let what = match res.status() {
            401 | 403 => "API 키를 확인해 주세요.",
            404 => "모델 이름을 확인해 주세요.",
            429 => "요청이 너무 많거나 사용량이 다 찼어요.",
            _ => "AI 서버가 요청을 거절했어요.",
        };
        return Err(format!("{what} ({} {why})", res.status()));
    }
    Ok(v)
}

pub async fn read_words(p: Provider, key: &str, model: &str, photos: &[String]) -> Result<Vec<Word>, String> {
    parse_words(&ask(p, key, model, PROMPT, photos).await?)
}

/// 글(과 사진)을 보내고 답 글을 받아요. photos: JPEG의 base64 (data: 머리말 없이)
pub async fn ask(p: Provider, key: &str, model: &str, prompt: &str, photos: &[String]) -> Result<String, String> {
    let text = match p {
        Provider::Gemini => {
            let mut parts: Vec<Value> = photos.iter().map(|d| json!({"inline_data": {"mime_type": "image/jpeg", "data": d}})).collect();
            parts.push(json!({"text": prompt}));
            let body = json!({"contents": [{"parts": parts}], "generationConfig": {"responseMimeType": "application/json"}});
            let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent", js_sys::encode_uri_component(model));
            let v = call("POST", &url, &[("content-type", "application/json"), ("x-goog-api-key", key)], Some(body.to_string())).await?;
            v["candidates"][0]["content"]["parts"].as_array().map(|a| a.iter().filter(|x| x["thought"] != true).filter_map(|x| x["text"].as_str()).collect::<String>()).unwrap_or_default()
        }
        Provider::Claude => {
            let mut content: Vec<Value> = photos.iter().map(|d| json!({"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": d}})).collect();
            content.push(json!({"type": "text", "text": prompt}));
            let mut body = json!({"model": model, "max_tokens": 32000, "messages": [{"role": "user", "content": content}]});
            let mut headers = vec![
                ("content-type", "application/json"),
                ("x-api-key", key),
                ("anthropic-version", "2023-06-01"),
                ("anthropic-dangerous-direct-browser-access", "true"),
            ];
            // 안전 분류기가 거절하면 서버가 다른 모델로 다시 시도해요 (지원하는 모델만)
            if ["claude-fable-5-2", "claude-opus-5-6", "claude-opus-5-5", "claude-opus-5", "claude-sonnet-5-6", "claude-sonnet-5-5"].contains(&model) {
                body["fallbacks"] = json!("default");
                headers.push(("anthropic-beta", "server-side-fallback-2026-07-01"));
            }
            let v = call("POST", "https://api.anthropic.com/v1/messages", &headers, Some(body.to_string())).await?;
            match v["stop_reason"].as_str() {
                Some("refusal") => return Err("Claude가 이 요청은 하지 않겠다고 했어요.".into()),
                Some("max_tokens") => return Err("답이 너무 길어졌어요. 사진을 나눠 넣어 주세요.".into()),
                _ => {}
            }
            v["content"].as_array().map(|a| a.iter().filter(|x| x["type"] == "text").filter_map(|x| x["text"].as_str()).collect::<String>()).unwrap_or_default()
        }
        Provider::Gpt => {
            let mut content: Vec<Value> = photos.iter().map(|d| json!({"type": "image_url", "image_url": {"url": format!("data:image/jpeg;base64,{d}")}})).collect();
            content.push(json!({"type": "text", "text": prompt}));
            let body = json!({"model": model, "response_format": {"type": "json_object"}, "messages": [{"role": "user", "content": content}]});
            let auth = format!("Bearer {key}");
            let v = call("POST", "https://api.openai.com/v1/chat/completions", &[("content-type", "application/json"), ("authorization", &auth)], Some(body.to_string())).await?;
            v["choices"][0]["message"]["content"].as_str().unwrap_or_default().to_string()
        }
    };
    Ok(text)
}

/// 이 키로 쓸 수 있는 모델 이름들
pub async fn list_models(p: Provider, key: &str) -> Result<Vec<String>, String> {
    let auth = format!("Bearer {key}");
    let v = match p {
        Provider::Gemini => call("GET", "https://generativelanguage.googleapis.com/v1beta/models?pageSize=1000", &[("x-goog-api-key", key)], None).await?,
        Provider::Claude => {
            let h = [("x-api-key", key), ("anthropic-version", "2023-06-01"), ("anthropic-dangerous-direct-browser-access", "true")];
            call("GET", "https://api.anthropic.com/v1/models?limit=1000", &h, None).await?
        }
        Provider::Gpt => call("GET", "https://api.openai.com/v1/models", &[("authorization", &auth)], None).await?,
    };
    let list = v[if p == Provider::Gemini { "models" } else { "data" }].as_array().cloned().unwrap_or_default();
    let mut names: Vec<String> = list
        .iter()
        .filter_map(|m| match p {
            Provider::Gemini => m["supportedGenerationMethods"].as_array()?.iter().any(|x| x == "generateContent").then(|| m["name"].as_str().map(|n| n.trim_start_matches("models/").to_string()))?,
            Provider::Claude => m["id"].as_str().map(str::to_string),
            Provider::Gpt => m["id"].as_str().filter(|n| n.starts_with("gpt-") || n.starts_with('o')).map(str::to_string),
        })
        .collect();
    if p != Provider::Claude {
        names.sort();
    }
    if names.is_empty() {
        return Err("쓸 수 있는 모델을 찾지 못했어요.".into());
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fenced_json() {
        let w = parse_words("```json\n{\"words\":[{\"word\":\" apple \",\"meaning\":\"사과\"},{\"word\":\"\",\"meaning\":\"x\"}]}\n```").unwrap();
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].word, "apple");
        assert!(parse_words("몰라요").is_err());
        assert!(parse_words("} {").is_err());
    }
}
