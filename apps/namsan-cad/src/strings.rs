//! Every user-visible string of the mobile app, in Korean and English. Add a [`Key`] and its
//! two texts together: the match in [`text`] is exhaustive, so a missing language fails to build.

/// The interface languages of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Ko,
    En,
}

impl Lang {
    /// The language for an engine language code (`"ko"` is Korean, everything else English).
    pub fn from_code(code: &str) -> Self {
        if code.starts_with("ko") { Self::Ko } else { Self::En }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    AppName,
    Tagline,
    OpenFile,
    OpenSample,
    RecentFiles,
    RecentEmpty,
    Back,
    More,
    Fit,
    Layers,
    Layouts,
    Measure,
    ComingSoon,
    Untitled,
}

/// Every key, for tests and tools that walk the whole table.
pub const ALL: [Key; 14] = [
    Key::AppName,
    Key::Tagline,
    Key::OpenFile,
    Key::OpenSample,
    Key::RecentFiles,
    Key::RecentEmpty,
    Key::Back,
    Key::More,
    Key::Fit,
    Key::Layers,
    Key::Layouts,
    Key::Measure,
    Key::ComingSoon,
    Key::Untitled,
];

/// The text of `key` in `lang`.
pub fn text(lang: Lang, key: Key) -> &'static str {
    let (ko, en) = match key {
        Key::AppName => ("Namsan CAD", "Namsan CAD"),
        Key::Tagline => ("DWG, DXF 도면을 어디서나", "View DWG and DXF drawings anywhere"),
        Key::OpenFile => ("파일 열기", "Open file"),
        Key::OpenSample => ("샘플 도면", "Sample drawing"),
        Key::RecentFiles => ("최근 파일", "Recent files"),
        Key::RecentEmpty => ("최근에 연 도면이 여기에 표시됩니다", "Drawings you open will appear here"),
        Key::Back => ("뒤로", "Back"),
        Key::More => ("더보기", "More"),
        Key::Fit => ("화면 맞춤", "Fit"),
        Key::Layers => ("레이어", "Layers"),
        Key::Layouts => ("배치", "Layouts"),
        Key::Measure => ("측정", "Measure"),
        Key::ComingSoon => ("곧 제공될 기능입니다", "Coming soon"),
        Key::Untitled => ("이름 없는 도면", "Untitled drawing"),
    };
    match lang {
        Lang::Ko => ko,
        Lang::En => en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_text_in_both_languages() {
        for key in ALL {
            assert!(!text(Lang::Ko, key).trim().is_empty(), "{key:?} ko");
            assert!(!text(Lang::En, key).trim().is_empty(), "{key:?} en");
        }
    }

    #[test]
    fn all_lists_each_key_once() {
        for (i, a) in ALL.iter().enumerate() {
            assert!(ALL.iter().skip(i + 1).all(|b| a != b), "{a:?} listed twice");
        }
    }

    #[test]
    fn korean_differs_from_english_where_translated() {
        assert_ne!(text(Lang::Ko, Key::OpenFile), text(Lang::En, Key::OpenFile));
        assert_eq!(Lang::from_code("ko"), Lang::Ko);
        assert_eq!(Lang::from_code("en"), Lang::En);
    }
}
