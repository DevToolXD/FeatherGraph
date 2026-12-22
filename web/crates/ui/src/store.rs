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
    pub model: String,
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
}

pub fn decks() -> Vec<Deck> {
    serde_json::from_str(&dom::store_get("fg-decks", "[]")).unwrap_or_default()
}
pub fn save_decks(d: &[Deck]) {
    if let Ok(s) = serde_json::to_string(d) {
        dom::store_set("fg-decks", &s);
    }
}
