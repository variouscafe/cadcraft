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
    LayerSearch,
    AllOn,
    LayerFrozen,
    NoLayerMatch,
    ModelTab,
    LayoutCurrent,
    LayoutHint,
    InfoType,
    InfoHandle,
    InfoLayer,
    InfoColor,
    InfoLinetype,
    InfoLineweight,
    InfoLength,
    InfoArea,
    InfoRadius,
    InfoDiameter,
    InfoAngle,
    InfoBlock,
    InfoText,
    InfoVertices,
    InfoScaleHint,
    TapToSelect,
    MeasureFirst,
    MeasureSecond,
    MeasureDistance,
    MeasureDx,
    MeasureDy,
    MeasureAngle,
    Copy,
    Copied,
    MeasureAgain,
    Done,
    SheetHandle,
    SnapEnd,
    SnapMid,
    SnapCen,
    SnapInt,
}

/// Every key, for tests and tools that walk the whole table.
pub const ALL: [Key; 71] = [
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
    Key::LayerSearch,
    Key::AllOn,
    Key::LayerFrozen,
    Key::NoLayerMatch,
    Key::ModelTab,
    Key::LayoutCurrent,
    Key::LayoutHint,
    Key::InfoType,
    Key::InfoHandle,
    Key::InfoLayer,
    Key::InfoColor,
    Key::InfoLinetype,
    Key::InfoLineweight,
    Key::InfoLength,
    Key::InfoArea,
    Key::InfoRadius,
    Key::InfoDiameter,
    Key::InfoAngle,
    Key::InfoBlock,
    Key::InfoText,
    Key::InfoVertices,
    Key::InfoScaleHint,
    Key::TapToSelect,
    Key::MeasureFirst,
    Key::MeasureSecond,
    Key::MeasureDistance,
    Key::MeasureDx,
    Key::MeasureDy,
    Key::MeasureAngle,
    Key::Copy,
    Key::Copied,
    Key::MeasureAgain,
    Key::Done,
    Key::SheetHandle,
    Key::SnapEnd,
    Key::SnapMid,
    Key::SnapCen,
    Key::SnapInt,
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
        Key::LayerSearch => ("레이어 검색", "Search layers"),
        Key::AllOn => ("모두 켜기", "All on"),
        Key::LayerFrozen => ("동결", "Frozen"),
        Key::NoLayerMatch => ("일치하는 레이어가 없습니다", "No layer matches"),
        Key::ModelTab => ("모형", "Model"),
        Key::LayoutCurrent => ("현재", "Current"),
        Key::LayoutHint => ("도면 공간과 배치(시트)를 바꿉니다", "Switch between model space and layouts"),
        Key::InfoType => ("종류", "Type"),
        Key::InfoHandle => ("핸들", "Handle"),
        Key::InfoLayer => ("레이어", "Layer"),
        Key::InfoColor => ("색", "Color"),
        Key::InfoLinetype => ("선종류", "Linetype"),
        Key::InfoLineweight => ("선가중치", "Lineweight"),
        Key::InfoLength => ("길이", "Length"),
        Key::InfoArea => ("면적", "Area"),
        Key::InfoRadius => ("반지름", "Radius"),
        Key::InfoDiameter => ("지름", "Diameter"),
        Key::InfoAngle => ("각도", "Angle"),
        Key::InfoBlock => ("블록 이름", "Block name"),
        Key::InfoText => ("문자 내용", "Text"),
        Key::InfoVertices => ("꼭짓점 수", "Vertices"),
        Key::InfoScaleHint => ("도면 단위", "Drawing units"),
        Key::TapToSelect => ("객체를 탭하면 정보가 표시됩니다", "Tap an object to see its information"),
        Key::MeasureFirst => ("첫 점을 탭하세요", "Tap the first point"),
        Key::MeasureSecond => ("둘째 점을 탭하세요", "Tap the second point"),
        Key::MeasureDistance => ("거리", "Distance"),
        Key::MeasureDx => ("ΔX", "ΔX"),
        Key::MeasureDy => ("ΔY", "ΔY"),
        Key::MeasureAngle => ("각도", "Angle"),
        Key::Copy => ("복사", "Copy"),
        Key::Copied => ("복사했습니다", "Copied"),
        Key::MeasureAgain => ("다시 측정", "Remeasure"),
        Key::Done => ("완료", "Done"),
        Key::SheetHandle => ("시트 크기 조절", "Resize sheet"),
        Key::SnapEnd => ("끝점", "Endpoint"),
        Key::SnapMid => ("중간점", "Midpoint"),
        Key::SnapCen => ("중심", "Center"),
        Key::SnapInt => ("교차점", "Intersection"),
    };
    match lang {
        Lang::Ko => ko,
        Lang::En => en,
    }
}

/// The label of an engine snap name (`SnapHit::name`).
pub fn snap_label(lang: Lang, name: &str) -> &'static str {
    let key = match name {
        "Endpoint" => Key::SnapEnd,
        "Midpoint" => Key::SnapMid,
        "Center" => Key::SnapCen,
        "Intersection" => Key::SnapInt,
        _ => return "",
    };
    text(lang, key)
}

/// "12 layers, 10 on".
pub fn layer_count(lang: Lang, total: usize, on: usize) -> String {
    match lang {
        Lang::Ko => format!("레이어 {total}개 · {on}개 켜짐"),
        Lang::En => format!("{total} layers · {on} on"),
    }
}

/// "3 objects selected".
pub fn objects_selected(lang: Lang, n: usize) -> String {
    match lang {
        Lang::Ko => format!("개체 {n}개 선택됨"),
        Lang::En => format!("{n} objects selected"),
    }
}

/// The engine's object type name (`EntityKind::type_name`, English) in `lang`.
pub fn type_label(lang: Lang, name: &str) -> String {
    if lang == Lang::En {
        return name.to_owned();
    }
    let ko = match name {
        "Line" => "선",
        "Point" => "점",
        "Circle" => "원",
        "Arc" => "호",
        "Ellipse" => "타원",
        "Polyline" => "폴리선",
        "3D Polyline" => "3D 폴리선",
        "Spline" => "스플라인",
        "Helix" => "나선",
        "Ray" => "반직선",
        "Xline" => "구성선",
        "Text" => "문자",
        "MText" => "여러 줄 문자",
        "Attribute Definition" => "속성 정의",
        "Block Reference" => "블록 참조",
        "Dimension" => "치수",
        "MLine" => "다중선",
        "Leader" => "지시선",
        "Multileader" => "다중 지시선",
        "Hatch" => "해치",
        "2D Solid" => "2D 솔리드",
        "Trace" => "트레이스",
        "3D Face" => "3D 면",
        "Polyface Mesh" => "폴리페이스 메쉬",
        "Region" => "영역",
        "Viewport" => "뷰포트",
        "Raster Image" => "래스터 이미지",
        "Wipeout" => "와이프아웃",
        "Table" => "표",
        "Tolerance" => "공차",
        "Proxy" => "프록시 개체",
        other => return other.to_owned(),
    };
    ko.to_owned()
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
    fn type_labels_translate_and_fall_back() {
        assert_eq!(type_label(Lang::Ko, "Circle"), "원");
        assert_eq!(type_label(Lang::En, "Circle"), "Circle");
        assert_eq!(type_label(Lang::Ko, "Something New"), "Something New");
        assert!(layer_count(Lang::Ko, 12, 10).contains("12"));
        assert!(objects_selected(Lang::En, 3).contains('3'));
    }

    #[test]
    fn korean_differs_from_english_where_translated() {
        assert_ne!(text(Lang::Ko, Key::OpenFile), text(Lang::En, Key::OpenFile));
        assert_eq!(Lang::from_code("ko"), Lang::Ko);
        assert_eq!(Lang::from_code("en"), Lang::En);
    }
}
