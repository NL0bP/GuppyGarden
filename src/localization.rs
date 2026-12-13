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

/// Select a language for the current thread until the returned guard is dropped.
#[must_use]
pub fn scoped_language(language: Language) -> impl Drop {
    // The guard must restore the same thread's language, including after a panic.
    struct Restore(Language, std::marker::PhantomData<*mut ()>);
    impl Drop for Restore {
        fn drop(&mut self) {
            LANGUAGE.set(self.0);
        }
    }
    Restore(LANGUAGE.replace(language), std::marker::PhantomData)
}

pub fn with_language<T>(language: Language, display: impl FnOnce() -> T) -> T {
    let _restore = scoped_language(language);
    display()
}

#[test]
fn scoped_language_restores_the_english_default_and_nested_choices() {
    assert_eq!(Language::default(), Language::English);
    assert_eq!(Language::from_code(""), Language::English);
    assert_eq!(language(), Language::English);
    {
        let _locale = scoped_language(Language::Russian);
        assert_eq!(language(), Language::Russian);
        assert_eq!(with_language(Language::English, language), Language::English);
        assert_eq!(language(), Language::Russian);
    }
    assert_eq!(language(), Language::English);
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
