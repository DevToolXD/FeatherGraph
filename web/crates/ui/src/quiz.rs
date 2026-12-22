//! 시험 순서와 채점 (화면과 상관없는 순수 로직).
//!
//! 한 바퀴(round): 모두 풀고, 못 맞힌 것만 다시 풀기를 다 맞힐 때까지 해요.
//! 그런 바퀴를 두 번 해요. 그래서 문제마다 정답을 두 번 맞혀야 끝나요.

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Ask {
    /// 낱말을 보고 뜻 쓰기
    Meaning,
    /// 뜻을 보고 스펠링 쓰기
    Spelling,
}

#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Question {
    pub ask: Ask,
    pub word: String,
    pub meaning: String,
}

pub const ROUNDS: u32 = 2;

#[derive(Clone, PartialEq, Debug)]
pub enum After {
    /// 이번 묶음에 문제가 남았어요
    Next,
    /// 묶음이 끝났어요: (푼 수, 맞힌 수, 다음에 풀 수, 새 바퀴인지)
    PassEnd { total: usize, right: usize, next: usize, new_round: bool },
    Done,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Quiz {
    all: Vec<Question>,
    queue: Vec<Question>,
    at: usize,
    wrong: Vec<Question>,
    pub round: u32,
}

fn shuffle<T>(v: &mut [T], rnd: &mut dyn FnMut() -> f64) {
    for i in (1..v.len()).rev() {
        let j = ((rnd() * (i + 1) as f64) as usize).min(i);
        v.swap(i, j);
    }
}

impl Quiz {
    pub fn new(all: Vec<Question>, rnd: &mut dyn FnMut() -> f64) -> Option<Quiz> {
        if all.is_empty() {
            return None;
        }
        let mut queue = all.clone();
        shuffle(&mut queue, rnd);
        Some(Quiz { all, queue, at: 0, wrong: Vec::new(), round: 1 })
    }
    /// 저장해 둔 것이 멀쩡한지
    pub fn usable(&self) -> bool {
        self.at < self.queue.len()
    }
    pub fn current(&self) -> &Question {
        &self.queue[self.at]
    }
    /// (지금 몇 번째, 이번 묶음 문제 수)
    pub fn progress(&self) -> (usize, usize) {
        (self.at + 1, self.queue.len())
    }
    /// 지금 문제의 결과를 적고 다음으로 가요
    pub fn advance(&mut self, correct: bool, rnd: &mut dyn FnMut() -> f64) -> After {
        if !correct {
            self.wrong.push(self.queue[self.at].clone());
        }
        if self.at + 1 < self.queue.len() {
            self.at += 1;
            return After::Next;
        }
        let total = self.queue.len();
        let right = total - self.wrong.len();
        let mut new_round = false;
        let mut next = std::mem::take(&mut self.wrong);
        if next.is_empty() {
            if self.round >= ROUNDS {
                return After::Done;
            }
            self.round += 1;
            new_round = true;
            next = self.all.clone();
        }
        shuffle(&mut next, rnd);
        self.queue = next;
        self.at = 0;
        After::PassEnd { total, right, next: self.queue.len(), new_round }
    }
}

/// 비교용으로 다듬기: 괄호 설명, 띄어쓰기, 물결표, 마침표를 빼고 소문자로
fn plain(s: &str) -> String {
    let mut depth = 0;
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '（' => depth += 1,
            ')' | ']' | '）' => depth = (depth - 1).max(0),
            _ if depth > 0 => {}
            '~' | '∼' | '〜' | '.' | '\'' | '’' | '-' => {}
            c if c.is_whitespace() => {}
            c => out.extend(c.to_lowercase()),
        }
    }
    out
}

/// 빈 답은 늘 틀린 거예요(모르는 것). 뜻은 여러 뜻 가운데 하나만 맞아도 돼요.
pub fn grade(q: &Question, answer: &str) -> bool {
    let a = plain(answer);
    if a.is_empty() {
        return false;
    }
    match q.ask {
        Ask::Spelling => a == plain(&q.word),
        Ask::Meaning => a == plain(&q.meaning) || q.meaning.split([',', ';', '/', '·', '、']).any(|m| plain(m) == a),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(ask: Ask, w: &str, m: &str) -> Question {
        Question { ask, word: w.into(), meaning: m.into() }
    }

    #[test]
    fn blank_is_wrong_and_grading_is_forgiving() {
        let m = q(Ask::Meaning, "run", "달리다, 운영하다 (회사를)");
        assert!(!grade(&m, "  "));
        assert!(grade(&m, "운영하다"));
        assert!(grade(&m, "달 리다"));
        assert!(!grade(&m, "걷다"));
        let s = q(Ask::Spelling, "Ice cream", "아이스크림");
        assert!(grade(&s, "icecream"));
        assert!(!grade(&s, "icecrem"));
    }

    // 20개: 10개 맞히면 못 맞힌 10개, 5개 맞히면 남은 5개, 다 맞히면 전체를 한 번 더
    #[test]
    fn retries_wrong_then_repeats_all_once() {
        let all: Vec<_> = (0..20).map(|i| q(Ask::Spelling, &format!("w{i}"), "뜻")).collect();
        let mut rnd = || 0.3;
        let mut z = Quiz::new(all, &mut rnd).unwrap();
        let mut pass = |z: &mut Quiz, right: usize| {
            let n = z.progress().1;
            let mut last = After::Next;
            for i in 0..n {
                last = z.advance(i < right, &mut rnd);
            }
            last
        };
        assert_eq!(pass(&mut z, 10), After::PassEnd { total: 20, right: 10, next: 10, new_round: false });
        assert_eq!(pass(&mut z, 5), After::PassEnd { total: 10, right: 5, next: 5, new_round: false });
        assert_eq!(pass(&mut z, 5), After::PassEnd { total: 5, right: 5, next: 20, new_round: true });
        assert_eq!(pass(&mut z, 20), After::Done);
    }
}
