//! 단어 탭: 사진 → AI가 읽기 → 확인하고 저장 → 시험.

use crate::ai;
use crate::dom::{self, esc};
use crate::quiz::{self, After, Ask, Question, Quiz, ROUNDS};
use crate::store::{self, Deck, Saved, Settings, Word};
use std::cell::RefCell;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

enum View {
    Home,
    Reading,
    /// 저장하기 전에 고치는 화면. into가 있으면 그 단어장에 덧붙여요
    Review { words: Vec<Word>, into: Option<f64> },
    Deck(f64),
    Ask,
    /// 답을 낸 뒤: (쓴 답, 맞았는지)
    Result { answer: String, correct: bool },
    Pass { total: usize, right: usize, next: usize, new_round: bool },
    Done,
}

struct State {
    view: View,
    quiz: Option<Quiz>,
    deck: f64,
    error: String,
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { view: View::Home, quiz: None, deck: 0.0, error: String::new() }) };
}

fn set(view: View) {
    STATE.with(|s| s.borrow_mut().view = view);
    render();
}

const CAMERA: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 8.5A2.5 2.5 0 0 1 6.500 6H8l1.500-2h5L16 6h1.500A2.500 2.500 0 0 1 20 8.500v8a2.500 2.500 0 0 1-2.500 2.500h-11A2.500 2.500 0 0 1 4 16.500Z"/><circle cx="12" cy="12.500" r="3.500"/></svg>"#;
const PHOTO: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3.500" y="4.500" width="17" height="15" rx="3"/><circle cx="9" cy="10" r="1.500"/><path d="M5 18l5-5 3.500 3.500 2.500-2.500 4.500 4"/></svg>"#;
const PEN: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 20l1-4L16.500 4.500a2.100 2.100 0 0 1 3 3L8 19Z"/><path d="M14.500 6.500l3 3"/></svg>"#;
const CHEV: &str = r#"<svg class="chev" viewBox="0 0 8 14" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M1.500 1.500 6.500 7l-5 5.500"/></svg>"#;

fn pick_row(id: &str, icon: &str, color: &str, title: &str, sub: &str, extra: &str) -> String {
    format!(r#"<li><label class="row"><span class="ri {color}">{icon}</span><span class="row-main"><b>{title}</b><span>{sub}</span></span>{CHEV}<input class="file" type="file" accept="image/*" data-f="photo" id="{id}" {extra}></label></li>"#)
}
fn photo_rows(into: &str) -> String {
    format!(
        r#"<ul class="card rows" data-into="{into}">{}{}<li><button type="button" class="row" data-act="manual" data-arg="{into}"><span class="ri gray">{PEN}</span><span class="row-main"><b>직접 쓰기</b><span>단어와 뜻을 손으로 넣어요</span></span>{CHEV}</button></li></ul>"#,
        pick_row("cam", CAMERA, "blue", "사진 찍기", "찍으면 AI가 단어를 읽어요", r#"capture="environment""#),
        pick_row("album", PHOTO, "green", "앨범에서 고르기", "여러 장도 돼요", "multiple"),
    )
}

fn find(id: f64) -> Option<Deck> {
    store::decks().into_iter().find(|d| d.id == id)
}

pub fn render() {
    let (title, back, html) = STATE.with(|s| {
        let st = s.borrow();
        let err = if st.error.is_empty() { String::new() } else { format!(r#"<p class="err card-err" role="alert">{}</p>"#, esc(&st.error)) };
        let (title, back, body) = match &st.view {
            View::Home => ("단어".to_string(), false, home()),
            View::Reading => ("읽는 중".into(), false, r#"<div class="card pad center"><span class="ring"></span><p class="card-body">AI가 사진 속 단어를 읽고 있어요</p></div>"#.into()),
            View::Review { words, .. } => ("확인하기".into(), true, review(words)),
            View::Deck(id) => match find(*id) {
                Some(d) => (d.title.clone(), true, deck(&d)),
                None => ("단어".into(), false, home()),
            },
            View::Ask => ("시험".into(), true, ask_view(st.quiz.as_ref(), None)),
            View::Result { answer, correct } => ("시험".into(), true, ask_view(st.quiz.as_ref(), Some((answer, *correct)))),
            View::Pass { total, right, next, new_round } => ("결과".into(), true, pass(*total, *right, *next, *new_round)),
            View::Done => (
                "끝".into(),
                true,
                r#"<div class="card pad center"><p class="eyebrow">다 외웠어요</p><h2 class="card-title">모든 문제를 두 번씩 맞혔어요</h2></div><div class="stack"><button type="button" class="btn primary" data-act="home-deck">단어장으로</button></div>"#.into(),
            ),
        };
        (title, back, err + &body)
    });
    dom::set_text("words-title", &title);
    dom::set_html("words-root", &html);
    dom::set_hidden("back", !(back && dom::screen_is("words")));
}

fn home() -> String {
    let decks = store::decks();
    let mut h = photo_rows("");
    h += r#"<h2 class="section-title">내 단어장</h2>"#;
    if decks.is_empty() {
        h += r#"<div class="card empty-card"><div class="empty-art"><span class="script-write">empty</span></div></div>"#;
    } else {
        h += r#"<ul class="card rows">"#;
        for d in decks.iter().rev() {
            h += &format!(r#"<li><button type="button" class="row" data-act="open" data-arg="{}"><span class="row-main"><b>{}</b><span>{}개</span></span>{CHEV}</button></li>"#, d.id, esc(&d.title), d.words.len());
        }
        h += "</ul>";
    }
    h
}

fn review(words: &[Word]) -> String {
    let mut h = format!(r#"<p class="lead">{}개를 확인해 주세요</p>"#, words.len());
    for (i, w) in words.iter().enumerate() {
        h += &format!(
            r#"<div class="card word-edit"><input data-f="word" data-i="{i}" value="{}" placeholder="단어" aria-label="단어" autocomplete="off" autocapitalize="off" spellcheck="false"><input data-f="meaning" data-i="{i}" value="{}" placeholder="뜻" aria-label="뜻" autocomplete="off"><button type="button" class="x" data-act="drop" data-arg="{i}" aria-label="지우기"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M7 7l10 10M17 7L7 17"/></svg></button></div>"#,
            esc(&w.word),
            esc(&w.meaning)
        );
    }
    h += r#"<div class="stack"><button type="button" class="btn" data-act="add-row">한 줄 더하기</button><button type="button" class="btn primary" data-act="save">저장하기</button></div>"#;
    h
}

fn deck(d: &Deck) -> String {
    let resume = store::saved(d.id).map_or(String::new(), |s| {
        let (at, n) = s.quiz.progress();
        format!(r#"<div class="card pad"><p class="eyebrow">풀던 시험</p><h2 class="card-title">{ROUNDS}바퀴 중 {}바퀴 · {at}/{n}</h2><div class="stack inner"><button type="button" class="btn primary" data-act="continue">이어서 풀기</button></div></div>"#, s.quiz.round)
    });
    let mut h = format!(
        r#"{resume}<div class="card pad"><p class="eyebrow">{n}개</p><h2 class="card-title">새로 시험 보기</h2><p class="card-body">문제마다 두 번 맞히면 끝나요. 모르면 빈칸으로 내요.</p><div class="stack inner"><button type="button" class="btn primary" data-act="start" data-arg="meaning">뜻 맞히기</button><button type="button" class="btn primary" data-act="start" data-arg="spelling">스펠링 맞히기</button><button type="button" class="btn primary" data-act="start" data-arg="both">둘 다</button></div></div><ul class="card rows">"#,
        n = d.words.len()
    );
    for w in &d.words {
        h += &format!(r#"<li><div class="row"><span class="row-main"><b>{}</b><span>{}</span></span></div></li>"#, esc(&w.word), esc(&w.meaning));
    }
    h += r#"</ul><h2 class="section-title">단어 더 넣기</h2>"#;
    h += &photo_rows(&d.id.to_string());
    h += r#"<div class="stack"><button type="button" class="btn danger" data-act="delete">단어장 지우기</button></div>"#;
    h
}

fn ask_view(quiz: Option<&Quiz>, result: Option<(&String, bool)>) -> String {
    let Some(z) = quiz else { return home() };
    let q = z.current();
    let (at, n) = z.progress();
    let (label, shown, hint, right) = match q.ask {
        Ask::Meaning => ("뜻을 써요", &q.word, "뜻", &q.meaning),
        Ask::Spelling => ("스펠링을 써요", &q.meaning, "단어", &q.word),
    };
    let mut h = format!(r#"<div class="card pad quiz"><p class="eyebrow">{ROUNDS}바퀴 중 {r}바퀴 · {at}/{n}</p><p class="meta">{label}</p><h2 class="big">{}</h2>"#, esc(shown), r = z.round);
    match result {
        None => {
            h += &format!(r#"<form id="answer" autocomplete="off"><input class="answer" id="answer-in" placeholder="{hint}" aria-label="{hint}" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" enterkeyhint="done"><button type="submit" class="btn primary">제출</button></form></div>"#);
        }
        Some((answer, correct)) => {
            let wrote = if answer.trim().is_empty() { "모르겠어요".to_string() } else { esc(answer) };
            h += &format!(
                r#"<p class="verdict {}">{}</p><p class="card-body">정답: <b>{}</b></p><p class="card-body">내 답: {wrote}</p><div class="stack inner"><button type="button" class="btn primary" id="next" data-act="next">다음</button>"#,
                if correct { "ok" } else { "no" },
                if correct { "맞았어요" } else { "틀렸어요" },
                esc(right)
            );
            // 뜻은 같은 말이 여러 가지라서, 직접 쓴 답은 맞음으로 바꿀 수 있어요
            if !correct && q.ask == Ask::Meaning && !answer.trim().is_empty() {
                h += r#"<button type="button" class="btn" data-act="accept">맞은 걸로 하기</button>"#;
            }
            h += "</div></div>";
        }
    }
    h
}

fn pass(total: usize, right: usize, next: usize, new_round: bool) -> String {
    let (head, body) = if new_round {
        (format!("{total}개를 다 맞혔어요"), format!("처음부터 {next}개를 한 번 더 풀어요"))
    } else {
        (format!("{total}개 중 {right}개 맞았어요"), format!("못 맞힌 {next}개를 다시 풀어요"))
    };
    format!(r#"<div class="card pad center"><h2 class="card-title">{head}</h2><p class="card-body">{body}</p></div><div class="stack"><button type="button" class="btn primary" data-act="resume">이어서 풀기</button></div>"#)
}

fn rnd() -> f64 {
    js_sys::Math::random()
}

fn today() -> String {
    let d = js_sys::Date::new_0();
    format!("{}월 {}일 단어장", d.get_month() + 1, d.get_date())
}

fn leave_allowed() -> bool {
    let ask = STATE.with(|s| match s.borrow().view {
        View::Review { .. } => Some("저장하지 않고 나갈까요?"),
        _ => None,
    });
    ask.is_none_or(|m| web_sys::window().and_then(|w| w.confirm_with_message(m).ok()).unwrap_or(true))
}

pub fn back() {
    if !leave_allowed() {
        return;
    }
    let deck = STATE.with(|s| {
        let st = s.borrow();
        match st.view {
            View::Deck(_) => None,
            View::Review { into, .. } => into,
            _ => Some(st.deck),
        }
    });
    STATE.with(|s| s.borrow_mut().error.clear());
    match deck.filter(|id| find(*id).is_some()) {
        Some(id) => set(View::Deck(id)),
        None => set(View::Home),
    }
}

/// 버튼(data-act) 처리
pub fn act(name: &str, arg: &str) {
    STATE.with(|s| s.borrow_mut().error.clear());
    match name {
        "open" => {
            let id = arg.parse().unwrap_or(0.0);
            STATE.with(|s| s.borrow_mut().deck = id);
            set(View::Deck(id));
            dom::scroll_top("sc-words");
        }
        "manual" => set(View::Review { words: vec![Word { word: String::new(), meaning: String::new() }], into: arg.parse().ok() }),
        "add-row" | "drop" => {
            STATE.with(|s| {
                if let View::Review { words, .. } = &mut s.borrow_mut().view {
                    if name == "add-row" {
                        words.push(Word { word: String::new(), meaning: String::new() });
                    } else if let Ok(i) = arg.parse::<usize>() {
                        if i < words.len() {
                            words.remove(i);
                        }
                    }
                }
            });
            render();
        }
        "save" => save(),
        "delete" => {
            let id = STATE.with(|s| s.borrow().deck);
            if web_sys::window().and_then(|w| w.confirm_with_message("이 단어장을 지울까요?").ok()).unwrap_or(false) {
                let mut d = store::decks();
                d.retain(|x| x.id != id);
                store::save_decks(&d);
                store::save_quiz(id, None);
                set(View::Home);
            }
        }
        "start" => start(arg),
        "continue" => resume(),
        "next" => next(false),
        "accept" => next(true),
        "resume" => {
            set(View::Ask);
            dom::focus("answer-in");
        }
        "home-deck" => {
            let id = STATE.with(|s| s.borrow().deck);
            set(View::Deck(id));
        }
        _ => {}
    }
}

/// 확인 화면의 칸을 고칠 때
pub fn edit(field: &str, i: usize, value: &str) {
    STATE.with(|s| {
        if let View::Review { words, .. } = &mut s.borrow_mut().view {
            if let Some(w) = words.get_mut(i) {
                if field == "word" {
                    w.word = value.into();
                } else {
                    w.meaning = value.into();
                }
            }
        }
    });
}

fn save() {
    let taken = STATE.with(|s| match &s.borrow().view {
        View::Review { words, into } => Some((words.clone(), *into)),
        _ => None,
    });
    let Some((words, into)) = taken else { return };
    let words: Vec<Word> = words.into_iter().map(|w| Word { word: w.word.trim().into(), meaning: w.meaning.trim().into() }).filter(|w| !w.word.is_empty() && !w.meaning.is_empty()).collect();
    if words.is_empty() {
        STATE.with(|s| s.borrow_mut().error = "단어와 뜻을 모두 쓴 줄이 있어야 해요.".into());
        return render();
    }
    let mut decks = store::decks();
    let id = match into.and_then(|id| decks.iter_mut().find(|d| d.id == id)) {
        Some(d) => {
            d.words.extend(words);
            d.id
        }
        None => {
            let id = js_sys::Date::now();
            decks.push(Deck { id, title: today(), words });
            id
        }
    };
    store::save_decks(&decks);
    STATE.with(|s| s.borrow_mut().deck = id);
    set(View::Deck(id));
    dom::scroll_top("sc-words");
}

fn start(kind: &str) {
    let Some(d) = find(STATE.with(|s| s.borrow().deck)) else { return };
    let kinds: &[Ask] = match kind {
        "meaning" => &[Ask::Meaning],
        "spelling" => &[Ask::Spelling],
        _ => &[Ask::Meaning, Ask::Spelling],
    };
    let list: Vec<Question> = d.words.iter().flat_map(|w| kinds.iter().map(move |k| Question { ask: *k, word: w.word.clone(), meaning: w.meaning.clone() })).collect();
    let Some(z) = Quiz::new(list, &mut rnd) else { return };
    if store::saved(d.id).is_some() && !web_sys::window().and_then(|w| w.confirm_with_message("풀던 시험을 버리고 처음부터 할까요?").ok()).unwrap_or(true) {
        return;
    }
    STATE.with(|s| s.borrow_mut().quiz = Some(z));
    keep(None);
    set(View::Ask);
    dom::scroll_top("sc-words");
    dom::focus("answer-in");
}

pub fn submit() {
    let answer = dom::by_id("answer-in").map(|e| dom::value(&e)).unwrap_or_default();
    let correct = STATE.with(|s| {
        let st = s.borrow();
        match (&st.view, &st.quiz) {
            (View::Ask, Some(z)) => Some(quiz::grade(z.current(), &answer)),
            _ => None,
        }
    });
    if let Some(correct) = correct {
        keep(Some((answer.clone(), correct)));
        set(View::Result { answer, correct });
        dom::scroll_top("sc-words");
        dom::focus("next");
    }
}

fn next(accept: bool) {
    let after = STATE.with(|s| {
        let mut st = s.borrow_mut();
        let View::Result { correct, .. } = st.view else { return None };
        st.quiz.as_mut().map(|z| z.advance(correct || accept, &mut rnd))
    });
    match after {
        Some(After::Done) => store::save_quiz(STATE.with(|s| s.borrow().deck), None),
        Some(_) => keep(None),
        None => {}
    }
    match after {
        Some(After::Next) => {
            set(View::Ask);
            dom::focus("answer-in");
        }
        Some(After::PassEnd { total, right, next, new_round }) => set(View::Pass { total, right, next, new_round }),
        Some(After::Done) => set(View::Done),
        None => {}
    }
}

/// 지금 시험을 저장해요
fn keep(answered: Option<(String, bool)>) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        let deck = st.deck;
        if let Some(quiz) = st.quiz.take() {
            let saved = Saved { quiz, answered };
            store::save_quiz(deck, Some(&saved));
            st.quiz = Some(saved.quiz);
        }
    });
}

fn resume() {
    let Some(s) = store::saved(STATE.with(|s| s.borrow().deck)) else { return render() };
    let answered = s.answered;
    STATE.with(|st| st.borrow_mut().quiz = Some(s.quiz));
    dom::scroll_top("sc-words");
    match answered {
        Some((answer, correct)) => set(View::Result { answer, correct }),
        None => {
            set(View::Ask);
            dom::focus("answer-in");
        }
    }
}

/// 사진을 줄여 JPEG base64로 (긴 쪽 2000px)
pub async fn shrink(file: web_sys::File) -> Result<String, JsValue> {
    let url = web_sys::Url::create_object_url_with_blob(&file)?;
    let img = web_sys::HtmlImageElement::new()?;
    img.set_src(&url);
    let ok = JsFuture::from(img.decode()).await;
    let _ = web_sys::Url::revoke_object_url(&url);
    ok?;
    let (w, h) = (img.natural_width() as f64, img.natural_height() as f64);
    let k = (2000.0 / w.max(h)).min(1.0);
    let canvas: web_sys::HtmlCanvasElement = dom::doc().create_element("canvas")?.unchecked_into();
    canvas.set_width((w * k).round() as u32);
    canvas.set_height((h * k).round() as u32);
    let ctx: web_sys::CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or(JsValue::NULL)?.unchecked_into();
    ctx.draw_image_with_html_image_element_and_dw_and_dh(&img, 0.0, 0.0, canvas.width() as f64, canvas.height() as f64)?;
    let data = canvas.to_data_url_with_type_and_encoder_options("image/jpeg", &JsValue::from_f64(0.85))?;
    data.split_once(',').map(|(_, d)| d.to_string()).ok_or(JsValue::NULL)
}

/// 사진을 고르면 바로 읽어요
pub fn photos(files: Vec<web_sys::File>, into: Option<f64>) {
    if files.is_empty() || STATE.with(|s| matches!(s.borrow().view, View::Reading)) {
        return;
    }
    let s = Settings::load();
    let p = s.provider();
    let (key, model) = (s.ai(p).key.clone(), s.model(p));
    let fail = move |msg: String| {
        STATE.with(|s| s.borrow_mut().error = msg);
        set(into.map_or(View::Home, View::Deck));
        dom::scroll_top("sc-words");
    };
    if key.is_empty() {
        return fail(format!("설정에서 {} API 키를 먼저 넣어 주세요.", p.name()));
    }
    STATE.with(|s| s.borrow_mut().error.clear());
    set(View::Reading);
    dom::scroll_top("sc-words");
    wasm_bindgen_futures::spawn_local(async move {
        let mut data = Vec::new();
        for f in files {
            match shrink(f).await {
                Ok(d) => data.push(d),
                Err(_) => return fail("사진을 열지 못했어요. 다른 사진으로 해 주세요.".into()),
            }
        }
        match ai::read_words(p, &key, &model, &data).await {
            Ok(words) => set(View::Review { words, into }),
            Err(e) => fail(e),
        }
    });
}
