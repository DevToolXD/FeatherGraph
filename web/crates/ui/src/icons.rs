//! 탭 아이콘. 28칸 격자 안에 그린 외곽선 아이콘이에요 (예전 app/icons.js에서 그대로 옮겼어요).
//! 선 굵기는 모두 같고, 끝과 꺾임은 둥글어요. 캔버스(Path2D)와 DOM(svg) 양쪽에서 같은 데이터를 써요.

pub const SIZE: f64 = 28.0;

#[derive(Clone, Copy)]
pub struct Part {
    pub d: &'static str,
    pub stroke: f64,
    pub fill: bool,
    pub alpha: f64,
    pub evenodd: bool,
    pub transform: Option<[f64; 6]>,
}

const UNTITLED: &[Part] = &[
    Part { d: "M9.2 10.3A4.8 4.8 0 1 1 15.7 14.7C14.5 15.5 14 16.3 14 17.9", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M14 23.2h.01", stroke: 2.3, fill: false, alpha: 1.0, evenodd: false, transform: None },
];

// 단어: 펼친 책
const WORDS: &[Part] = &[
    Part { d: "M14 7.5C11.500 5.500 8 5 3.500 5.500V21.500C8 21 11.500 21.500 14 23.500C16.500 21.500 20 21 24.500 21.500V5.500C20 5 16.500 5.500 14 7.500Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M14 7.5V23.5", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
];

// 수학: 더하기, 빼기, 곱하기, 나누기
const MATH: &[Part] = &[
    Part { d: "M8 4.500v8M4 8.500h8M16 8.500h8", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M5 16.500l6 6M11 16.500l-6 6M16 19.500h8", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M20 16h.01M20 23h.01", stroke: 2.3, fill: false, alpha: 1.0, evenodd: false, transform: None },
];

// AI: 네 갈래 반짝임
const AI: &[Part] = &[
    Part { d: "M12 4C13 10 15 12 21 13C15 14 13 16 12 22C11 16 9 14 3 13C9 12 11 10 12 4Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M22 3.500V9.500M19 6.500H25", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
];
const STAR: &[Part] = &[
    Part { d: "M14 3.500L17.100 10.200L24.500 11.100L19 16.100L20.500 23.400L14 19.700L7.500 23.400L9 16.100L3.500 11.100L10.900 10.200Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
];
const CLOCK: &[Part] = &[
    Part { d: "M14 4A10 10 0 1 1 14 24A10 10 0 1 1 14 4Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M14 8.500V14L18 16.500", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
];
const NOTE: &[Part] = &[
    Part { d: "M7 3.500H21V24.500H7Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M10.500 9H17.500M10.500 14H17.500M10.500 19H14.500", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
];
const GAME: &[Part] = &[
    Part { d: "M9 8.500H19A6.500 6.500 0 0 1 19 21.500H9A6.500 6.500 0 0 1 9 8.500Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M9 12V18M6 15H12M18 16.500h.01M21 13.500h.01", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
];
const CALENDAR: &[Part] = &[
    Part { d: "M4.500 6H23.500V24H4.500Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M4.500 11.500H23.500M9.500 3.500V8M18.500 3.500V8", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
];
const HEART: &[Part] = &[
    Part { d: "M14 23C7 18.500 3.500 14.500 3.500 10.500A5.500 5.500 0 0 1 14 8A5.500 5.500 0 0 1 24.500 10.500C24.500 14.500 21 18.500 14 23Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
];

// 설정: 톱니바퀴
const SETTINGS: &[Part] = &[
    Part { d: "M11.62 5.11L12.24 2.23L15.76 2.23L16.38 5.11A9.2 9.2 0 0 1 18.60 6.03L21.08 4.43L23.57 6.92L21.97 9.40A9.2 9.2 0 0 1 22.89 11.62L25.77 12.24L25.77 15.76L22.89 16.38A9.2 9.2 0 0 1 21.97 18.60L23.57 21.08L21.08 23.57L18.60 21.97A9.2 9.2 0 0 1 16.38 22.89L15.76 25.77L12.24 25.77L11.62 22.89A9.2 9.2 0 0 1 9.40 21.97L6.92 23.57L4.43 21.08L6.03 18.60A9.2 9.2 0 0 1 5.11 16.38L2.23 15.76L2.23 12.24L5.11 11.62A9.2 9.2 0 0 1 6.03 9.40L4.43 6.92L6.92 4.43L9.40 6.03A9.2 9.2 0 0 1 11.62 5.11Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M14 10.4A3.6 3.6 0 1 1 14 17.6 3.6 3.6 0 0 1 14 10.4Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
];

/// 탭 이름 → 아이콘 (탭 구조는 config.rs)
pub fn icon(name: &str) -> Option<&'static [Part]> {
    Some(match name {
        "untitled" => UNTITLED,
        "ai" => AI,
        "star" => STAR,
        "clock" => CLOCK,
        "note" => NOTE,
        "game" => GAME,
        "calendar" => CALENDAR,
        "heart" => HEART,
        "words" => WORDS,
        "math" => MATH,
        "settings" => SETTINGS,
        _ => return None,
    })
}
