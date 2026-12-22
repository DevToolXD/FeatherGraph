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

// 설정: 톱니바퀴
const SETTINGS: &[Part] = &[
    Part { d: "M11.62 5.11L12.24 2.23L15.76 2.23L16.38 5.11A9.2 9.2 0 0 1 18.60 6.03L21.08 4.43L23.57 6.92L21.97 9.40A9.2 9.2 0 0 1 22.89 11.62L25.77 12.24L25.77 15.76L22.89 16.38A9.2 9.2 0 0 1 21.97 18.60L23.57 21.08L21.08 23.57L18.60 21.97A9.2 9.2 0 0 1 16.38 22.89L15.76 25.77L12.24 25.77L11.62 22.89A9.2 9.2 0 0 1 9.40 21.97L6.92 23.57L4.43 21.08L6.03 18.60A9.2 9.2 0 0 1 5.11 16.38L2.23 15.76L2.23 12.24L5.11 11.62A9.2 9.2 0 0 1 6.03 9.40L4.43 6.92L6.92 4.43L9.40 6.03A9.2 9.2 0 0 1 11.62 5.11Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
    Part { d: "M14 10.4A3.6 3.6 0 1 1 14 17.6 3.6 3.6 0 0 1 14 10.4Z", stroke: 1.5, fill: false, alpha: 1.0, evenodd: false, transform: None },
];

/// 탭 이름 → 아이콘 (탭은 아직 모두 무제예요)
pub fn icon(name: &str) -> Option<&'static [Part]> {
    Some(match name {
        n if n.starts_with("untitled") => UNTITLED,
        "words" => WORDS,
        "settings" => SETTINGS,
        _ => return None,
    })
}
