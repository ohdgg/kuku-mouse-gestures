//! Распознавание жеста: траектория мыши -> строка направлений ("D", "DR", ...).

/// Минимальная длина отрезка в пикселях, чтобы засчитать направление.
const STEP: i32 = 30;

#[derive(Default)]
pub struct Recognizer {
    anchor: (i32, i32),
    pattern: String,
}

impl Recognizer {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            anchor: (x, y),
            pattern: String::new(),
        }
    }

    pub fn push(&mut self, x: i32, y: i32) {
        let (dx, dy) = (x - self.anchor.0, y - self.anchor.1);
        if dx.abs().max(dy.abs()) < STEP {
            return;
        }
        let dir = if dx.abs() > dy.abs() {
            if dx > 0 { 'R' } else { 'L' }
        } else if dy > 0 {
            'D'
        } else {
            'U'
        };
        // Ограничение длины, чтобы строка не росла при долгом рисовании.
        if !self.pattern.ends_with(dir) && self.pattern.len() < 16 {
            self.pattern.push(dir);
        }
        self.anchor = (x, y);
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(points: &[(i32, i32)]) -> String {
        let mut r = Recognizer::new(0, 0);
        for &(x, y) in points {
            r.push(x, y);
        }
        r.pattern().to_string()
    }

    #[test]
    fn click_with_jitter_is_not_a_gesture() {
        assert_eq!(run(&[(3, 4), (-5, 2), (10, 10)]), "");
    }

    #[test]
    fn straight_line_is_one_direction() {
        let down: Vec<_> = (1..=40).map(|i| (i % 3, i * 5)).collect();
        assert_eq!(run(&down), "D");
    }

    #[test]
    fn corner_gives_two_directions() {
        assert_eq!(run(&[(0, 50), (0, 100), (50, 102), (100, 103)]), "DR");
    }

    #[test]
    fn up_and_left() {
        assert_eq!(run(&[(0, -60), (-60, -60)]), "UL");
    }
}
