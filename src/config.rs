//! Чтение файла gestures.txt.

use crate::lang::Lang;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Прокрутка колесом: положительное число — вверх, отрицательное — вниз.
    Scroll(i32),
    /// Сочетание клавиш: коды Windows, нажимаются по порядку.
    Keys(Vec<u16>),
}

#[derive(Debug, Default)]
pub struct Config {
    pub gestures: Vec<(String, Action)>,
    /// Маски имён процессов (в нижнем регистре), где жесты не работают.
    pub exclude: Vec<String>,
}

impl Config {
    pub fn action(&self, pattern: &str) -> Option<&Action> {
        self.gestures
            .iter()
            .find(|(p, _)| p == pattern)
            .map(|(_, a)| a)
    }

    pub fn is_excluded(&self, process: &str) -> bool {
        let name = process.to_lowercase();
        !name.is_empty() && self.exclude.iter().any(|mask| matches_mask(mask, &name))
    }
}

/// Сравнение с маской, где `*` заменяет любую (в том числе пустую) часть имени.
fn matches_mask(mask: &str, name: &str) -> bool {
    let mut parts = mask.split('*');
    let first = parts.next().unwrap_or("");
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let mut parts: Vec<&str> = parts.collect();
    // Без звёздочки имя должно совпасть целиком.
    let Some(last) = parts.pop() else {
        return rest.is_empty();
    };
    for part in parts {
        match rest.find(part) {
            Some(i) => rest = &rest[i + part.len()..],
            None => return false,
        }
    }
    rest.ends_with(last)
}

/// Файл настроек, который создаётся при первом запуске.
pub fn default_text(lang: Lang) -> &'static str {
    lang.pick(
        include_str!("defaults/gestures.ru.txt"),
        include_str!("defaults/gestures.en.txt"),
    )
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ErrorKind {
    NoEquals,
    EmptyProcess,
    ProcessPath,
    BadGesture,
    RepeatedDirection,
    DuplicateGesture,
    BadCount,
    UnknownKey,
    UnknownAction,
}

#[derive(Debug)]
pub struct ParseError {
    /// Номер строки, начиная с 1.
    pub line: usize,
    pub kind: ErrorKind,
    pub text: String,
}

impl ParseError {
    pub fn message(&self, lang: Lang) -> String {
        use ErrorKind::*;
        let reason = match self.kind {
            NoEquals => lang.pick("нет знака =", "missing ="),
            EmptyProcess => lang.pick("укажите имя процесса", "process name required"),
            ProcessPath => lang.pick(
                "нужно имя процесса без пути",
                "use a process name without a path",
            ),
            BadGesture => lang.pick(
                "жест состоит только из U, D, L, R",
                "a gesture may contain only U, D, L, R",
            ),
            RepeatedDirection => lang.pick(
                "одинаковые направления подряд не распознаются",
                "the same direction cannot be repeated in a row",
            ),
            DuplicateGesture => lang.pick("этот жест уже задан", "this gesture is already defined"),
            BadCount => lang.pick(
                "нужно число от 1 до 100",
                "a number from 1 to 100 is required",
            ),
            UnknownKey => lang.pick("неизвестная клавиша", "unknown key"),
            UnknownAction => lang.pick("неизвестное действие", "unknown action"),
        };
        let line = lang.pick("строка", "line");
        format!("{line} {}: {reason}: {}", self.line, self.text)
    }
}

pub fn parse(text: &str) -> Result<Config, ParseError> {
    let mut config = Config::default();
    // Блокнот может добавить BOM в начало файла.
    for (n, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let err = |kind| ParseError {
            line: n + 1,
            kind,
            text: raw.to_string(),
        };
        let (left, right) = line
            .split_once('=')
            .ok_or_else(|| err(ErrorKind::NoEquals))?;
        let left = left.trim();

        if left.eq_ignore_ascii_case("exclude") {
            let mask = right.trim().trim_matches('"').trim();
            if mask.is_empty() || mask.chars().all(|c| c == '*') {
                return Err(err(ErrorKind::EmptyProcess));
            }
            if mask.contains(['\\', '/']) {
                return Err(err(ErrorKind::ProcessPath));
            }
            config.exclude.push(mask.to_lowercase());
            continue;
        }

        let pattern = left.to_ascii_uppercase();
        if pattern.is_empty() || !pattern.chars().all(|c| "UDLR".contains(c)) {
            return Err(err(ErrorKind::BadGesture));
        }
        if pattern.as_bytes().windows(2).any(|w| w[0] == w[1]) {
            return Err(err(ErrorKind::RepeatedDirection));
        }
        if config.action(&pattern).is_some() {
            return Err(err(ErrorKind::DuplicateGesture));
        }
        let words: Vec<String> = right
            .split_whitespace()
            .map(str::to_ascii_lowercase)
            .collect();
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let action = match words.as_slice() {
            ["scroll", dir @ ("up" | "down"), count] => {
                let count: i32 = count
                    .parse()
                    .ok()
                    .filter(|c| (1..=100).contains(c))
                    .ok_or_else(|| err(ErrorKind::BadCount))?;
                Action::Scroll(if *dir == "up" { count } else { -count })
            }
            ["keys", combo] => Action::Keys(
                combo
                    .split('+')
                    .map(|k| key_code(k).ok_or_else(|| err(ErrorKind::UnknownKey)))
                    .collect::<Result<_, _>>()?,
            ),
            _ => return Err(err(ErrorKind::UnknownAction)),
        };
        config.gestures.push((pattern, action));
    }
    Ok(config)
}

/// Виртуальные коды клавиш Windows.
fn key_code(name: &str) -> Option<u16> {
    Some(match name {
        "ctrl" => 0x11,
        "shift" => 0x10,
        "alt" => 0x12,
        "ralt" => 0xA5,
        "browserback" => 0xA6,
        "browserforward" => 0xA7,
        "win" => 0x5B,
        "enter" => 0x0D,
        "esc" => 0x1B,
        "tab" => 0x09,
        "space" => 0x20,
        "backspace" => 0x08,
        "pageup" => 0x21,
        "pagedown" => 0x22,
        "end" => 0x23,
        "home" => 0x24,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "delete" => 0x2E,
        _ => {
            if let [c] = name.as_bytes() {
                if c.is_ascii_alphanumeric() {
                    return Some(c.to_ascii_uppercase() as u16);
                }
            }
            let n: u16 = name.strip_prefix('f')?.parse().ok()?;
            if !(1..=12).contains(&n) {
                return None;
            }
            0x70 + n - 1
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANGUAGES: [Lang; 2] = [Lang::Ru, Lang::En];

    #[test]
    fn default_config_matches_agreed_gestures() {
        let expected: [(&str, &[u16]); 7] = [
            ("U", &[0x11, 0x24]),
            ("D", &[0x11, 0x23]),
            ("L", &[0xA6]),
            ("R", &[0xA7]),
            ("DR", &[0x11, 0x57]),
            ("UR", &[0x11, 0x54]),
            ("RU", &[0x11, 0x4E]),
        ];
        for lang in LANGUAGES {
            let c = parse(default_text(lang)).unwrap();
            assert_eq!(c.gestures.len(), expected.len());
            for (pattern, keys) in expected {
                assert_eq!(
                    c.action(pattern),
                    Some(&Action::Keys(keys.to_vec())),
                    "{pattern}"
                );
            }
            assert!(c.exclude.is_empty());
        }
    }

    #[test]
    fn errors_name_the_line_in_both_languages() {
        let e = parse("# x\nD = keys foo").unwrap_err();
        assert_eq!((e.line, e.kind), (2, ErrorKind::UnknownKey));
        assert_eq!(e.message(Lang::En), "line 2: unknown key: D = keys foo");
        assert!(
            e.message(Lang::Ru)
                .starts_with("строка 2: неизвестная клавиша")
        );
    }

    #[test]
    fn alt_variants_are_still_available() {
        let c = parse("L = keys alt+left\nR = keys ralt+right").unwrap();
        assert_eq!(c.action("L"), Some(&Action::Keys(vec![0x12, 0x25])));
        assert_eq!(c.action("R"), Some(&Action::Keys(vec![0xA5, 0x27])));
    }

    #[test]
    fn every_commented_exclusion_works_when_enabled() {
        for lang in LANGUAGES {
            let c = parse(&default_text(lang).replace("# exclude", "exclude")).unwrap();
            assert_eq!(c.exclude.len(), 20);
        }
    }

    #[test]
    fn exclusions_ignore_case_and_support_masks() {
        let c = parse("exclude = Adobe Premiere Pro.exe\nEXCLUDE=Ableton Live*.exe # музыка\nexclude = \"gimp*.exe\"").unwrap();
        assert!(c.is_excluded("adobe premiere pro.EXE"));
        assert!(c.is_excluded("Ableton Live 12 Suite.exe"));
        assert!(c.is_excluded("gimp-3.exe"));
        assert!(!c.is_excluded("chrome.exe"));
        assert!(!c.is_excluded("gimp-3.exe.bak"));
        assert!(!c.is_excluded("mygimp.exe"));
        assert!(!c.is_excluded(""));
    }

    #[test]
    fn mask_edge_cases() {
        assert!(matches_mask("a*b*c", "a-b-c"));
        assert!(matches_mask("*cad.exe", "acad.exe"));
        assert!(!matches_mask("ab*ba", "aba"));
        assert!(!matches_mask("maya.exe", "maya.exe2"));
    }

    #[test]
    fn rejects_mistakes() {
        for bad in [
            "X = keys f5",
            "DD = keys f5",
            "D = keys foo",
            "D = scroll down 0",
            "D",
            "D = keys f5\nD = keys f1",
            "exclude = ",
            "exclude = *",
            "exclude = C:\\x\\a.exe",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
