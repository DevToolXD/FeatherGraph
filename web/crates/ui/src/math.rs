//! 수학 탭: 학년·학기·요청(사진)으로 문제를 만들고 풀어요.
//! 남은 문제가 적어지면 뒤에서 미리 더 만들고, 틀린 문제의 비슷한 문제도 바로 만들어 둬요.

use crate::ai;
use crate::dom::{self, esc};
use crate::mathq::{self, Problem, GRADES};
use crate::store::Settings;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;

/// 저장하는 것: 나갔다 와도 그대로예요 (사진은 커서 저장하지 않아요)
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
struct Math {
    grade: String,
    semester: u8,
    request: String,
    /// 풀 문제들 (맨 앞이 지금 문제)
    queue: Vec<Problem>,
    /// 답을 내고 아직 넘어가지 않은 것: (쓴 답, 맞았는지)
    answered: Option<(String, bool)>,
    /// 다시 풀기·비슷한 문제 (있으면 queue보다 먼저)
    extra: Option<Problem>,
    solved: u32,
    right: u32,
    /// 오답 노트
    wrong: Vec<Problem>,
    seen: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Home,
    Solve,
}

enum Similar {
    Making,
    Ready(Problem),
    Failed(String),
}

struct State {
    math: Math,
    view: View,
    photos: Vec<String>,
    /// 새로 시작할 때마다 늘려서, 늦게 온 옛 답은 버려요
    session: u32,
    making: bool,
    reading_photos: bool,
    error: String,
    similar: HashMap<String, Similar>,
    /// 비슷한 문제를 기다리는 중이면 원래 문제
    waiting: Option<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        math: load(), view: View::Home, photos: Vec::new(), session: 0, making: false,
        reading_photos: false, error: String::new(), similar: HashMap::new(), waiting: None,
    });
}

fn load() -> Math {
    let mut m: Math = serde_json::from_str(&dom::store_get("fg-math", "{}")).unwrap_or_default();
    if m.grade.is_empty() {
        m.grade = "중1".into();
    }
    m.semester = m.semester.clamp(1, 2);
    m
}
fn keep(m: &Math) {
    if let Ok(s) = serde_json::to_string(m) {
        dom::store_set("fg-math", &s);
    }
}
fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

const FIRST: usize = 3;
const MORE: usize = 5;
/// 남은 문제가 이만큼이면 미리 더 만들어요
const LOW: usize = 3;

struct Who {
    p: ai::Provider,
    key: String,
    model: String,
}
fn who() -> Result<Who, String> {
    let s = Settings::load();
    let p = s.provider();
    let key = s.ai(p).key.clone();
    if key.is_empty() {
        return Err(format!("설정에서 {} API 키를 먼저 넣어 주세요.", p.name()));
    }
    Ok(Who { p, key, model: s.math_model(p) })
}

/// 문제를 뒤에서 만들어요 (이미 만드는 중이면 그만)
fn refill(count: usize) {
    let w = match who() {
        Ok(w) => w,
        Err(e) => return with(|s| s.error = e),
    };
    let Some((session, prompt, photos)) = with(|s| {
        if s.making {
            return None;
        }
        s.making = true;
        s.error.clear();
        let from = s.math.seen.len().saturating_sub(20);
        let prompt = mathq::new_prompt(&s.math.grade, s.math.semester, &s.math.request, count, !s.photos.is_empty(), &s.math.seen[from..]);
        Some((s.session, prompt, s.photos.clone()))
    }) else {
        return;
    };
    wasm_bindgen_futures::spawn_local(async move {
        let got = ai::ask(w.p, &w.key, &w.model, &prompt, &photos).await.and_then(|t| mathq::parse(&t));
        let waiting_on_it = with(|s| {
            if s.session != session {
                return false;
            }
            s.making = false;
            let empty = s.math.queue.is_empty();
            match got {
                Ok(list) => {
                    s.math.seen.extend(list.iter().map(|p| p.question.clone()));
                    let extra = s.math.seen.len().saturating_sub(40);
                    s.math.seen.drain(..extra);
                    s.math.queue.extend(list);
                    keep(&s.math);
                }
                Err(e) => s.error = e,
            }
            empty
        });
        // 풀고 있는 화면은 다시 그리지 않아요 (쓰던 답이 지워지지 않게)
        if waiting_on_it {
            render();
            dom::focus("m-answer-in");
        }
    });
}

fn top_up() {
    if with(|s| s.math.queue.len() < LOW && s.error.is_empty()) {
        refill(MORE);
    }
}

/// 틀린 문제의 비슷한 문제를 미리 만들어 둬요
fn make_similar(p: &Problem) {
    let Ok(w) = who() else { return };
    let q = p.question.clone();
    let prompt = with(|s| {
        if matches!(s.similar.get(&q), Some(Similar::Making | Similar::Ready(_))) {
            return None;
        }
        s.similar.insert(q.clone(), Similar::Making);
        Some(mathq::similar_prompt(&s.math.grade, s.math.semester, p))
    });
    let Some(prompt) = prompt else { return };
    wasm_bindgen_futures::spawn_local(async move {
        let got = ai::ask(w.p, &w.key, &w.model, &prompt, &[]).await.and_then(|t| mathq::parse(&t));
        with(|s| {
            let v = match got {
                Ok(mut l) => Similar::Ready(l.remove(0)),
                Err(e) => Similar::Failed(e),
            };
            s.similar.insert(q.clone(), v);
        });
        if with(|s| s.waiting.as_deref() == Some(q.as_str())) {
            open_similar(&q);
        }
    });
}

/// 비슷한 문제가 준비됐으면 열고, 아니면 기다려요
fn open_similar(q: &str) {
    with(|s| match s.similar.remove(q) {
        Some(Similar::Ready(p)) => {
            leave_current(&mut s.math);
            s.math.extra = Some(p);
            s.waiting = None;
            s.view = View::Solve;
            keep(&s.math);
        }
        Some(Similar::Failed(e)) => {
            s.waiting = None;
            s.error = e;
        }
        other => {
            if let Some(o) = other {
                s.similar.insert(q.into(), o);
                s.waiting = Some(q.into());
            }
        }
    });
    render();
    dom::scroll_top("sc-math");
    dom::focus("m-answer-in");
}

/// 지금 문제를 다 본 것으로 치고 치워요
fn leave_current(m: &mut Math) {
    if m.answered.take().is_some() && m.extra.take().is_none() && !m.queue.is_empty() {
        m.queue.remove(0);
    }
    m.extra = None;
}

fn current(m: &Math) -> Option<&Problem> {
    m.extra.as_ref().or_else(|| m.queue.first())
}

const CHEV: &str = r#"<svg class="chev" viewBox="0 0 8 14" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M1.500 1.500 6.500 7l-5 5.500"/></svg>"#;

fn waiting(text: &str) -> String {
    format!(r#"<div class="card pad center"><span class="ring"></span><p class="card-body">{text}</p></div>"#)
}

fn home(s: &State) -> String {
    let m = &s.math;
    let mut h = String::new();
    if !m.queue.is_empty() || m.extra.is_some() {
        h += &format!(r#"<div class="card pad"><p class="eyebrow">풀던 문제 · {} {}학기</p><h2 class="card-title">{}개 중 {}개 맞았어요</h2><div class="stack inner"><button type="button" class="btn primary" data-act="m-continue">이어서 풀기</button></div></div>"#, esc(&m.grade), m.semester, m.solved, m.right);
    }
    let opts: String = GRADES.iter().map(|g| format!(r#"<option value="{g}"{}>{g}</option>"#, if *g == m.grade { " selected" } else { "" })).collect();
    let photos = if s.reading_photos {
        "사진을 넣는 중이에요".to_string()
    } else if s.photos.is_empty() {
        "사진 첨부하기".to_string()
    } else {
        format!("사진 {}장 첨부됨", s.photos.len())
    };
    h += &format!(
        r#"<h2 class="section-title">문제 만들기</h2><div class="card form-card">
<label class="field">학년<select data-f="grade">{opts}</select></label>
<div class="field">학기</div><div class="gseg" style="--n:2;--i:{i}" id="sem-seg"><button type="button" data-act="m-sem" data-arg="1" aria-pressed="{a}">1학기</button><button type="button" data-act="m-sem" data-arg="2" aria-pressed="{b}">2학기</button></div>
<label class="field">요청<textarea data-f="request" rows="3" placeholder="예: 분수의 나눗셈, 서술형 위주로">{req}</textarea></label>
<label class="btn photo-btn">{photos}<input class="file" type="file" accept="image/*" multiple data-f="mphoto"></label>
{drop}<button type="button" class="btn primary" data-act="m-start">문제 만들기</button></div>"#,
        i = m.semester - 1,
        a = m.semester == 1,
        b = m.semester == 2,
        req = esc(&m.request),
        drop = if s.photos.is_empty() { "" } else { r#"<div class="stack inner" style="margin:0 0 10px"><button type="button" class="btn" data-act="m-unphoto">사진 빼기</button></div>"# },
    );
    if !m.wrong.is_empty() {
        h += r#"<h2 class="section-title">오답 노트</h2><ul class="card rows">"#;
        for (i, p) in m.wrong.iter().enumerate().rev() {
            h += &format!(r#"<li><button type="button" class="row" data-act="m-note" data-arg="{i}"><span class="row-main"><b class="clip">{}</b><span>다시 풀기</span></span>{CHEV}</button></li><li><button type="button" class="row" data-act="m-note-similar" data-arg="{i}"><span class="row-main"><span>위 문제와 비슷한 문제 풀기</span></span>{CHEV}</button></li>"#, esc(&p.question));
        }
        h += "</ul>";
    }
    h
}

fn solve(s: &State) -> String {
    if s.waiting.is_some() {
        return waiting("비슷한 문제를 만들고 있어요");
    }
    let m = &s.math;
    let Some(p) = current(m) else {
        return if s.making {
            waiting("문제를 만들고 있어요")
        } else {
            r#"<div class="stack"><button type="button" class="btn primary" data-act="m-retry">다시 만들기</button></div>"#.into()
        };
    };
    let head = if m.extra.is_some() { "다시 도전".to_string() } else { format!("{}번째 문제", m.solved + u32::from(m.answered.is_none())) };
    let unit = if p.unit.is_empty() { String::new() } else { format!(" ({})", esc(&p.unit)) };
    let mut h = format!(r#"<div class="card pad quiz"><p class="eyebrow">{} {}학기 · {head}</p><p class="question">{}</p>"#, esc(&m.grade), m.semester, esc(&p.question));
    match &m.answered {
        None => {
            h += &format!(r#"<form id="m-answer" autocomplete="off"><input class="answer" id="m-answer-in" placeholder="답{unit}" aria-label="답" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" enterkeyhint="done"><button type="submit" class="btn primary">제출</button></form></div>"#);
        }
        Some((answer, correct)) => {
            let wrote = if answer.trim().is_empty() { "모르겠어요".to_string() } else { esc(answer) };
            h += &format!(
                r#"<p class="verdict {}">{}</p><p class="card-body">정답: <b>{}{}</b></p><p class="card-body">내 답: {wrote}</p><p class="card-body explain">{}</p><div class="stack inner">"#,
                if *correct { "ok" } else { "no" },
                if *correct { "맞았어요" } else { "틀렸어요" },
                esc(&p.answer),
                unit,
                esc(&p.explanation)
            );
            if *correct {
                h += r#"<button type="button" class="btn primary" id="m-next" data-act="m-next">다음 문제</button>"#;
            } else {
                h += r#"<button type="button" class="btn primary" id="m-next" data-act="m-similar">비슷한 문제 풀기</button><button type="button" class="btn" data-act="m-again">이 문제 다시 풀기</button><button type="button" class="btn" data-act="m-next">다음 문제</button>"#;
                if !answer.trim().is_empty() {
                    h += r#"<button type="button" class="btn" data-act="m-accept">맞은 걸로 하기</button>"#;
                }
            }
            h += "</div></div>";
        }
    }
    h
}

pub fn render() {
    let (title, back, html) = with(|s| {
        let err = if s.error.is_empty() { String::new() } else { format!(r#"<p class="err card-err" role="alert">{}</p>"#, esc(&s.error)) };
        match s.view {
            View::Home => ("수학", false, err + &home(s)),
            View::Solve => ("문제 풀기", true, err + &solve(s)),
        }
    });
    if !dom::screen_is("math") {
        // 다른 탭에 있으면 돌아올 때 그려요
        return;
    }
    dom::set_text("math-title", title);
    dom::set_html("math-root", &html);
    dom::set_hidden("back", !back);
}

fn show(view: View) {
    with(|s| s.view = view);
    render();
    dom::scroll_top("sc-math");
    if view == View::Solve {
        dom::focus("m-answer-in");
    }
}

pub fn back() {
    with(|s| {
        s.waiting = None;
        s.error.clear();
    });
    show(View::Home);
}

pub fn form(field: &str, value: &str) {
    with(|s| {
        match field {
            "grade" if GRADES.contains(&value) => s.math.grade = value.into(),
            "request" => s.math.request = value.chars().take(500).collect(),
            _ => return,
        }
        keep(&s.math);
    });
}

pub fn photos(files: Vec<web_sys::File>) {
    if files.is_empty() {
        return;
    }
    with(|s| {
        s.reading_photos = true;
        s.error.clear();
    });
    render();
    wasm_bindgen_futures::spawn_local(async move {
        let mut data = Vec::new();
        let mut failed = false;
        for f in files {
            match crate::words::shrink(f).await {
                Ok(d) => data.push(d),
                Err(_) => failed = true,
            }
        }
        with(|s| {
            s.reading_photos = false;
            s.photos = data;
            if failed {
                s.error = "열지 못한 사진이 있어요.".into();
            }
        });
        render();
    });
}

fn start() {
    if let Err(e) = who() {
        with(|s| s.error = e);
        render();
        return dom::scroll_top("sc-math");
    }
    if with(|s| s.reading_photos) {
        return;
    }
    with(|s| {
        s.session += 1;
        s.making = false;
        s.error.clear();
        s.waiting = None;
        s.similar.clear();
        let m = &mut s.math;
        m.queue.clear();
        m.answered = None;
        m.extra = None;
        m.solved = 0;
        m.right = 0;
        m.seen.clear();
        keep(m);
    });
    refill(FIRST);
    show(View::Solve);
}

fn record(m: &mut Math, p: Problem, correct: bool) {
    m.wrong.retain(|w| w.question != p.question);
    if !correct {
        m.wrong.push(p);
        let extra = m.wrong.len().saturating_sub(50);
        m.wrong.drain(..extra);
    }
}

pub fn submit() {
    let answer = dom::by_id("m-answer-in").map(|e| dom::value(&e)).unwrap_or_default();
    let wrong = with(|s| {
        if s.math.answered.is_some() {
            return None;
        }
        let p = current(&s.math)?.clone();
        let correct = mathq::grade(&p, &answer);
        s.math.answered = Some((answer, correct));
        if s.math.extra.is_none() {
            s.math.solved += 1;
            s.math.right += u32::from(correct);
        }
        record(&mut s.math, p.clone(), correct);
        keep(&s.math);
        (!correct).then_some(p)
    });
    if let Some(p) = &wrong {
        make_similar(p);
    }
    render();
    dom::scroll_top("sc-math");
    dom::focus("m-next");
    top_up();
}

pub fn act(name: &str, arg: &str) {
    with(|s| s.error.clear());
    match name {
        "m-sem" => {
            with(|s| {
                s.math.semester = if arg == "2" { 2 } else { 1 };
                keep(&s.math);
            });
            // 흰 칸이 미끄러지도록 표시만 바꿔요
            if let Some(seg) = dom::by_id("sem-seg") {
                let i = usize::from(arg == "2");
                let _ = seg.style().set_property("--i", &i.to_string());
                for (n, b) in dom::qsa(&seg, "button").iter().enumerate() {
                    let _ = b.set_attribute("aria-pressed", if n == i { "true" } else { "false" });
                }
            }
        }
        "m-unphoto" => {
            with(|s| s.photos.clear());
            render();
        }
        "m-start" => start(),
        "m-continue" => {
            show(View::Solve);
            top_up();
        }
        "m-retry" => {
            refill(FIRST);
            render();
        }
        "m-next" => {
            with(|s| {
                leave_current(&mut s.math);
                keep(&s.math);
            });
            // 더 풀 문제도 없고 만드는 중도 아니면 새로 만들어요
            if with(|s| s.math.queue.is_empty()) {
                refill(FIRST);
            }
            show(View::Solve);
            top_up();
        }
        "m-again" => {
            with(|s| {
                if let Some(p) = current(&s.math).cloned() {
                    leave_current(&mut s.math);
                    s.math.extra = Some(p);
                    keep(&s.math);
                }
            });
            show(View::Solve);
        }
        "m-similar" => {
            if let Some(p) = with(|s| current(&s.math).cloned()) {
                make_similar(&p);
                open_similar(&p.question);
            }
        }
        "m-accept" => {
            with(|s| {
                let Some(p) = current(&s.math).cloned() else { return };
                if let Some((_, correct)) = &mut s.math.answered {
                    if !*correct {
                        *correct = true;
                        if s.math.extra.is_none() {
                            s.math.right += 1;
                        }
                        record(&mut s.math, p, true);
                        keep(&s.math);
                    }
                }
            });
            render();
        }
        "m-note" | "m-note-similar" => {
            let Some(p) = with(|s| arg.parse::<usize>().ok().and_then(|i| s.math.wrong.get(i).cloned())) else { return };
            if name == "m-note" {
                with(|s| {
                    leave_current(&mut s.math);
                    s.math.extra = Some(p);
                    keep(&s.math);
                });
                show(View::Solve);
            } else {
                with(|s| s.view = View::Solve);
                make_similar(&p);
                open_similar(&p.question);
            }
        }
        _ => {}
    }
}
