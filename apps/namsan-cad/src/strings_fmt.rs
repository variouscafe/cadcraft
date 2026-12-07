//! Strings that are built from a value (counts, engine names), split from the `strings.rs` table.

use crate::strings::{Key, Lang, text};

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
    fn type_labels_translate_and_fall_back() {
        assert_eq!(type_label(Lang::Ko, "Circle"), "원");
        assert_eq!(type_label(Lang::En, "Circle"), "Circle");
        assert_eq!(type_label(Lang::Ko, "Something New"), "Something New");
        assert!(layer_count(Lang::Ko, 12, 10).contains("12"));
        assert!(objects_selected(Lang::En, 3).contains('3'));
    }
}
