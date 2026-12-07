use std::cell::Cell;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Language {
    Russian,
    #[default]
    English,
}

impl Language {
    pub fn from_code(code: &str) -> Self {
        if code == "ru" {
            Self::Russian
        } else {
            Self::English
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Russian => "ru",
            Self::English => "en",
        }
    }
}

thread_local! {
    static LANGUAGE: Cell<Language> = const { Cell::new(Language::English) };
}

pub fn language() -> Language {
    LANGUAGE.get()
}

pub fn pick(russian: &'static str, english: &'static str) -> &'static str {
    match language() {
        Language::Russian => russian,
        Language::English => english,
    }
}

pub fn with_language<T>(language: Language, display: impl FnOnce() -> T) -> T {
    struct Restore(Language);
    impl Drop for Restore {
        fn drop(&mut self) {
            LANGUAGE.set(self.0);
        }
    }
    let _restore = Restore(LANGUAGE.replace(language));
    display()
}

static ENGLISH: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../assets/translations.en.json"))
        .expect("bundled English translations")
});

pub fn text(russian: &str) -> &str {
    if language() == Language::English {
        ENGLISH.get(russian).map(String::as_str).unwrap_or(russian)
    } else {
        russian
    }
}

// Both formats are checked by rustc, including named captures.
#[macro_export]
macro_rules! localized_format {
    ($ru:literal, $en:literal $(, $($args:tt)*)?) => {
        if $crate::localization::language() == $crate::localization::Language::English {
            format!($en $(, $($args)*)?)
        } else {
            format!($ru $(, $($args)*)?)
        }
    };
}
