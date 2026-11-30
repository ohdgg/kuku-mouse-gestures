//! Два языка интерфейса: русский и английский.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lang {
    Ru,
    En,
}

impl Lang {
    /// По идентификатору языка Windows (LANGID): русский или, иначе, английский.
    pub fn from_langid(id: u16) -> Self {
        const RUSSIAN: u16 = 0x19;
        // Младшие 10 бит — основной язык, старшие — региональный вариант.
        if id & 0x3FF == RUSSIAN {
            Lang::Ru
        } else {
            Lang::En
        }
    }

    pub fn pick(self, ru: &'static str, en: &'static str) -> &'static str {
        match self {
            Lang::Ru => ru,
            Lang::En => en,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn russian_or_english() {
        assert_eq!(Lang::from_langid(0x0419), Lang::Ru);
        assert_eq!(Lang::from_langid(0x0819), Lang::Ru); // русский (Молдова)
        assert_eq!(Lang::from_langid(0x0409), Lang::En);
        assert_eq!(Lang::from_langid(0x0407), Lang::En);
    }
}
