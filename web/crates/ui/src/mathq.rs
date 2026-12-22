//! 수학 문제: AI에게 보낼 글, 답 읽기, 채점 (화면과 상관없는 순수 로직).

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Problem {
    pub question: String,
    pub answer: String,
    #[serde(default)]
    pub accept: Vec<String>,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub explanation: String,
}

pub const GRADES: [&str; 12] = ["초1", "초2", "초3", "초4", "초5", "초6", "중1", "중2", "중3", "고1", "고2", "고3"];

const SHAPE: &str = "Write everything in Korean. Use plain text only, no LaTeX or Markdown: fractions as 3/4, powers as x^2, roots as √. \
Every problem must be solvable from its text alone (no figures). Each answer must be short and easy to type on a phone \
(a number, fraction, or short expression or word). Put a unit such as cm in \"unit\", not in \"answer\". \
List other correct ways to write the answer in \"accept\". Solve each problem yourself and check the answer before replying. \
\"explanation\" is a short step-by-step solution. Reply with only JSON in this shape: \
{\"problems\":[{\"question\":\"...\",\"answer\":\"12\",\"accept\":[],\"unit\":\"cm\",\"explanation\":\"...\"}]}";

/// 새 문제 묶음. seen은 이미 낸 문제(겹치지 않게)
pub fn new_prompt(grade: &str, semester: u8, request: &str, count: usize, with_photos: bool, seen: &[String]) -> String {
    let mut s = format!("Make {count} math problems for a Korean student: {grade} (Korean school grade), semester {semester}, following the Korean national curriculum for that semester. ");
    if !request.trim().is_empty() {
        s += &format!("The student asks for: {}. ", request.trim());
    }
    if with_photos {
        s += "The attached photos show the kind of problems or material the student wants. Base the new problems on them. ";
    }
    if !seen.is_empty() {
        s += &format!("Do not repeat these problems already given:\n- {}\n", seen.join("\n- "));
    }
    s + SHAPE
}

pub fn similar_prompt(grade: &str, semester: u8, p: &Problem) -> String {
    format!(
        "A Korean student ({grade}, semester {semester}) got this math problem wrong. Make 1 new problem of the same type and difficulty with different numbers or context.\nProblem: {}\n{SHAPE}",
        p.question
    )
}

pub fn parse(text: &str) -> Result<Vec<Problem>, String> {
    let bad = || "AI 답에서 문제를 읽지 못했어요. 다시 해 주세요.".to_string();
    let (a, b) = (text.find('{').ok_or_else(bad)?, text.rfind('}').ok_or_else(bad)?);
    let v: Value = serde_json::from_str(text.get(a..=b).ok_or_else(bad)?).map_err(|_| bad())?;
    // 답이 숫자로 와도 받아요
    let text_of = |x: &Value| match x {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    };
    let list: Vec<Problem> = v["problems"]
        .as_array()
        .ok_or_else(bad)?
        .iter()
        .map(|p| Problem {
            question: text_of(&p["question"]),
            answer: text_of(&p["answer"]),
            accept: p["accept"].as_array().map(|a| a.iter().map(text_of).filter(|s| !s.is_empty()).collect()).unwrap_or_default(),
            unit: text_of(&p["unit"]),
            explanation: text_of(&p["explanation"]),
        })
        .filter(|p| !p.question.is_empty() && !p.answer.is_empty())
        .collect();
    if list.is_empty() {
        return Err(bad());
    }
    Ok(list)
}

fn plain(s: &str, unit: &str) -> String {
    let mut s: String = s.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase().replace('−', "-");
    let unit: String = unit.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
    if !unit.is_empty() {
        if let Some(rest) = s.strip_suffix(&unit) {
            s = rest.to_string();
        }
    }
    if let Some(rest) = s.strip_prefix("x=") {
        s = rest.to_string();
    }
    s.trim_end_matches('.').to_string()
}

/// "1,234" 처럼 세 자리씩 끊은 수만 쉼표를 빼요 ("2,3" 같은 두 답은 그대로)
fn ungroup(s: &str) -> Option<String> {
    let int = s.trim_start_matches('-').split('.').next()?;
    let mut groups = int.split(',');
    let head = groups.next()?;
    let ok = (1..=3).contains(&head.len()) && groups.clone().count() > 0 && groups.all(|g| g.len() == 3 && g.bytes().all(|b| b.is_ascii_digit()));
    ok.then(|| s.replace(',', ""))
}

/// 수라면 값으로: 12, -0.5, 3/4, 대분수 "1 1/2"
fn number(raw: &str, unit: &str) -> Option<f64> {
    let words: Vec<&str> = raw.split_whitespace().collect();
    if let [whole, frac, rest @ ..] = words.as_slice() {
        if frac.contains('/') && (rest.is_empty() || rest.concat() == unit) {
            let w: f64 = whole.parse().ok()?;
            let f = number(frac, unit)?;
            return Some(if whole.starts_with('-') { w - f } else { w + f });
        }
    }
    let s = plain(raw, unit);
    let s = ungroup(&s).unwrap_or(s);
    let one = |t: &str| t.parse::<f64>().ok().filter(|v| v.is_finite());
    match s.split_once('/') {
        Some((a, b)) => Some(one(a)? / one(b).filter(|v| *v != 0.0)?),
        None => one(&s),
    }
}

/// 빈 답은 늘 틀린 거예요
pub fn grade(p: &Problem, answer: &str) -> bool {
    let mine = plain(answer, &p.unit);
    if mine.is_empty() {
        return false;
    }
    std::iter::once(&p.answer).chain(&p.accept).any(|right| {
        // 둘 다 수면 값으로 비교해요 (대분수 "1 1/2"가 글자로 "11/2"와 같아지지 않게)
        match (number(answer, &p.unit), number(right, &p.unit)) {
            (Some(a), Some(b)) => (a - b).abs() < 1e-9,
            _ => mine == plain(right, &p.unit),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(answer: &str, unit: &str) -> Problem {
        Problem { question: "q".into(), answer: answer.into(), accept: vec![], unit: unit.into(), explanation: String::new() }
    }

    #[test]
    fn grades_numbers_by_value() {
        assert!(grade(&p("3/4", ""), "0.75"));
        assert!(grade(&p("3/2", ""), "1 1/2"));
        assert!(!grade(&p("11/2", ""), "1 1/2"));
        assert!(grade(&p("12", "cm"), "12 cm"));
        assert!(grade(&p("1000", ""), "1,000"));
        assert!(grade(&p("-2", ""), "x = −2"));
        assert!(!grade(&p("23", ""), "2,3"));
        assert!(!grade(&p("12", ""), " "));
        assert!(!grade(&p("1/0", ""), "5"));
    }

    #[test]
    fn parses_numbers_as_answers() {
        let v = parse("{\"problems\":[{\"question\":\"1+1\",\"answer\":2,\"explanation\":\"\"},{\"question\":\"\",\"answer\":\"1\"}]}").unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].answer, "2");
    }
}
