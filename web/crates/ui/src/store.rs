//! 이 기기에 저장하는 것: AI 설정(키·모델)과 단어장.

use crate::ai::Provider;
use crate::dom;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Word {
    pub word: String,
    pub meaning: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Deck {
    pub id: f64,
    pub title: String,
    pub words: Vec<Word>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    pub key: String,
    /// 단어 읽기에 쓸 모델
    pub model: String,
    /// 수학 문제에 쓸 모델
    pub math: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub provider: String,
    pub gemini: Ai,
    pub claude: Ai,
    pub gpt: Ai,
}

impl Settings {
    pub fn load() -> Settings {
        serde_json::from_str(&dom::store_get("fg-settings", "{}")).unwrap_or_default()
    }
    pub fn save(&self) {
        if let Ok(s) = serde_json::to_string(self) {
            dom::store_set("fg-settings", &s);
        }
    }
    pub fn provider(&self) -> Provider {
        Provider::from_id(&self.provider)
    }
    pub fn ai(&self, p: Provider) -> &Ai {
        match p {
            Provider::Gemini => &self.gemini,
            Provider::Claude => &self.claude,
            Provider::Gpt => &self.gpt,
        }
    }
    pub fn ai_mut(&mut self, p: Provider) -> &mut Ai {
        match p {
            Provider::Gemini => &mut self.gemini,
            Provider::Claude => &mut self.claude,
            Provider::Gpt => &mut self.gpt,
        }
    }
    pub fn model(&self, p: Provider) -> String {
        let m = self.ai(p).model.trim();
        if m.is_empty() { p.default_model() } else { m }.to_string()
    }
    pub fn math_model(&self, p: Provider) -> String {
        let m = self.ai(p).math.trim();
        if m.is_empty() { p.default_math_model() } else { m }.to_string()
    }
}

/// 풀던 시험: 나갔다 와도 바퀴와 순서가 그대로예요
#[derive(Serialize, Deserialize)]
pub struct Saved {
    pub quiz: crate::quiz::Quiz,
    /// 답을 내고 아직 다음을 누르지 않은 것: (쓴 답, 맞았는지)
    pub answered: Option<(String, bool)>,
}

fn quiz_key(deck: f64) -> String {
    format!("fg-quiz-{deck}")
}
pub fn saved(deck: f64) -> Option<Saved> {
    serde_json::from_str::<Saved>(&dom::store_get(&quiz_key(deck), "")).ok().filter(|s| s.quiz.usable())
}
pub fn save_quiz(deck: f64, s: Option<&Saved>) {
    let text = s.and_then(|s| serde_json::to_string(s).ok()).unwrap_or_default();
    dom::store_set(&quiz_key(deck), &text);
}

pub fn decks() -> Vec<Deck> {
    serde_json::from_str(&dom::store_get("fg-decks", "[]")).unwrap_or_default()
}
pub fn save_decks(d: &[Deck]) {
    if let Ok(s) = serde_json::to_string(d) {
        dom::store_set("fg-decks", &s);
    }
}
