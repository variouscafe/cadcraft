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
    Opening,
    ErrEmptyTitle,
    ErrEmptyHint,
    ErrUnsupportedTitle,
    ErrUnsupportedHint,
    ErrTooLargeTitle,
    ErrTooLargeHint,
    ErrCorruptTitle,
    ErrDwgHint,
    ErrDxfHint,
    ErrUnreadableTitle,
    ErrUnreadableHint,
    Details,
    Close,
    Cancel,
    Delete,
    DeleteRecentHint,
    LongPressHint,
    PartialRead,
}

/// Every key, for tests and tools that walk the whole table.
pub const ALL: [Key; 33] = [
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
    Key::Opening,
    Key::ErrEmptyTitle,
    Key::ErrEmptyHint,
    Key::ErrUnsupportedTitle,
    Key::ErrUnsupportedHint,
    Key::ErrTooLargeTitle,
    Key::ErrTooLargeHint,
    Key::ErrCorruptTitle,
    Key::ErrDwgHint,
    Key::ErrDxfHint,
    Key::ErrUnreadableTitle,
    Key::ErrUnreadableHint,
    Key::Details,
    Key::Close,
    Key::Cancel,
    Key::Delete,
    Key::DeleteRecentHint,
    Key::LongPressHint,
    Key::PartialRead,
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
        Key::Opening => ("여는 중…", "Opening…"),
        Key::ErrEmptyTitle => ("빈 파일입니다", "This file is empty"),
        Key::ErrEmptyHint => ("파일에 내용이 없습니다. 내려받다가 끊겼을 수 있으니 파일을 다시 받아서 열어 보세요.", "The file has no content. The download may have been interrupted: get the file again and retry."),
        Key::ErrUnsupportedTitle => ("지원하지 않는 파일입니다", "Unsupported file"),
        Key::ErrUnsupportedHint => ("DWG와 DXF 도면만 열 수 있습니다.", "Only DWG and DXF drawings can be opened."),
        Key::ErrTooLargeTitle => ("파일이 너무 큽니다", "This file is too large"),
        Key::ErrTooLargeHint => ("앱이 열 수 있는 크기(512MB)를 넘었습니다. 도면을 나누거나 정리해서 다시 시도해 주세요.", "It is larger than the app can open (512 MB). Split or purge the drawing and try again."),
        Key::ErrCorruptTitle => ("도면을 읽을 수 없습니다", "Can't read this drawing"),
        Key::ErrDwgHint => ("파일이 손상되었거나 지원하지 않는 DWG 버전일 수 있습니다. CAD 프로그램에서 DXF 또는 이전 버전 DWG(예: AutoCAD 2018)로 다시 저장해 열어 보세요.", "The file may be damaged, or saved in a DWG version that is not supported. Save it again from your CAD program as DXF or an older DWG version (for example AutoCAD 2018) and retry."),
        Key::ErrDxfHint => ("파일이 손상되었거나 올바른 DXF 형식이 아닐 수 있습니다. CAD 프로그램에서 DXF로 다시 저장해 보세요.", "The file may be damaged or not valid DXF. Save it again as DXF from your CAD program and retry."),
        Key::ErrUnreadableTitle => ("파일을 가져오지 못했습니다", "Couldn't get the file"),
        Key::ErrUnreadableHint => ("저장 공간이 부족하거나 파일 접근이 끊겼을 수 있습니다. 파일을 다시 선택해 주세요.", "The device may be out of storage, or access to the file was lost. Pick the file again."),
        Key::Details => ("자세한 내용", "Details"),
        Key::Close => ("닫기", "Close"),
        Key::Cancel => ("취소", "Cancel"),
        Key::Delete => ("삭제", "Delete"),
        Key::DeleteRecentHint => ("앱 안의 사본과 기록만 삭제합니다. 원본 파일은 그대로입니다.", "Removes the app's copy and history entry only. Your original file is not touched."),
        Key::LongPressHint => ("항목을 길게 누르면 삭제할 수 있습니다", "Press and hold an item to remove it"),
        Key::PartialRead => ("일부 요소가 표시되지 않을 수 있습니다", "Some elements may not be displayed"),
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
