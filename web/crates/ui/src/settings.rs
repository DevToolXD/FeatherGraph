//! 설정 화면: 사진을 읽을 AI를 고르고, 회사마다 API 키와 모델을 넣어요.

use crate::ai::{self, Provider};
use crate::dom::{self, esc};
use crate::store::Settings;

pub fn render() {
    let s = Settings::load();
    let now = s.provider();
    let i = Provider::ALL.iter().position(|p| *p == now).unwrap_or(0);
    let mut h = format!(r#"<h2 class="section-title">사진 읽기에 쓸 AI</h2><div class="pad-x"><div class="gseg" style="--n:3;--i:{i}" id="ai-seg">"#);
    for p in Provider::ALL {
        h += &format!(r#"<button type="button" data-act="provider" data-arg="{}" aria-pressed="{}">{}</button>"#, p.id(), p == now, p.name());
    }
    h += "</div></div>";
    for p in Provider::ALL {
        let a = s.ai(p);
        h += &format!(
            r#"<h2 class="section-title">{name}</h2><div class="card form-card">
<label class="field">API 키<input type="password" data-f="key" data-p="{id}" value="{key}" placeholder="키를 붙여 넣어요" autocomplete="off" autocapitalize="off" spellcheck="false"></label>
<label class="field">모델<input type="text" data-f="model" data-p="{id}" value="{model}" placeholder="{def}" autocomplete="off" autocapitalize="off" spellcheck="false"></label>
<div id="models-{id}"></div>
<button type="button" class="btn" data-act="models" data-arg="{id}">모델 목록 불러오기</button></div>"#,
            name = p.name(),
            id = p.id(),
            key = esc(&a.key),
            model = esc(&s.model(p)),
            def = p.default_model(),
        );
    }
    h += r#"<p class="note">키는 이 기기에만 저장하고, 사진을 읽을 때 그 회사에만 보내요.</p>"#;
    dom::set_html("settings-root", &h);
}

pub fn choose(id: &str) {
    let mut s = Settings::load();
    s.provider = id.into();
    s.save();
    // 흰 칸이 미끄러지도록 다시 그리지 않고 표시만 바꿔요
    let i = Provider::ALL.iter().position(|p| p.id() == id).unwrap_or(0);
    if let Some(seg) = dom::by_id("ai-seg") {
        let _ = seg.style().set_property("--i", &i.to_string());
        for (n, b) in dom::qsa(&seg, "button").iter().enumerate() {
            let _ = b.set_attribute("aria-pressed", if n == i { "true" } else { "false" });
        }
    }
}

pub fn input(field: &str, provider: &str, value: &str) {
    let mut s = Settings::load();
    let a = s.ai_mut(Provider::from_id(provider));
    match field {
        "key" => a.key = value.trim().into(),
        "model" => a.model = value.trim().into(),
        _ => return,
    }
    s.save();
}

pub fn load_models(id: &str) {
    let p = Provider::from_id(id);
    let key = Settings::load().ai(p).key.clone();
    let slot = format!("models-{id}");
    if key.is_empty() {
        dom::set_html(&slot, r#"<p class="err">먼저 API 키를 넣어 주세요.</p>"#);
        return;
    }
    dom::set_html(&slot, r#"<p class="note left">불러오는 중이에요</p>"#);
    wasm_bindgen_futures::spawn_local(async move {
        let h = match ai::list_models(p, &key).await {
            Ok(names) => {
                let now = Settings::load().model(p);
                let opts: String = names.iter().map(|n| format!(r#"<option value="{0}"{1}>{0}</option>"#, esc(n), if *n == now { " selected" } else { "" })).collect();
                format!(r#"<label class="field">목록에서 고르기<select data-f="pick" data-p="{}"><option value="">모델을 골라요</option>{opts}</select></label>"#, p.id())
            }
            Err(e) => format!(r#"<p class="err">{}</p>"#, esc(&e)),
        };
        dom::set_html(&slot, &h);
    });
}

/// 목록에서 고르면 모델 칸에 넣고 저장해요
pub fn pick(provider: &str, value: &str) {
    if value.is_empty() {
        return;
    }
    input("model", provider, value);
    if let Some(root) = dom::by_id("settings-root") {
        let sel = format!(r#"input[data-f="model"][data-p="{}"]"#, Provider::from_id(provider).id());
        for e in dom::qsa(&root, &sel) {
            dom::set_value(&e, value);
        }
    }
}
