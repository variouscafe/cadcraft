//! What the "Drawing information" sheet shows: file format and version, units, extents, counts.
//! Pure (it reads a [`Drawing`]), so it is tested on the desktop.

use cadcraft_engine::doc::{Drawing, Space};

use crate::measure::{Units, unit_name};
use crate::strings::{Key, Lang, text};

/// Label and value rows, in order.
pub fn rows(d: &Drawing, title: &str, lang: Lang) -> Vec<(String, String)> {
    let t = |k: Key| text(lang, k).to_owned();
    let units = Units::of(d);
    let mut rows = vec![(t(Key::DocName), title.to_owned())];
    rows.push((t(Key::DocFormat), format_line(title, version_name(d))));
    rows.push((t(Key::DocUnits), unit_line(lang, units.insunits)));
    let model = d.extents(&Space::Model);
    if !model.is_empty() && model.width().is_finite() && model.height().is_finite() {
        rows.push((t(Key::DocExtents), format!("{} × {}", units.length(model.width()), units.length(model.height()))));
    }
    rows.push((t(Key::DocObjects), d.entity_count().to_string()));
    rows.push((t(Key::DocLayers), d.layers.iter().count().to_string()));
    rows.push((t(Key::DocLayouts), d.layouts.iter().count().to_string()));
    rows
}

/// The AutoCAD release a `$ACADVER` value (`AC1032`) names.
pub fn release_name(acadver: &str) -> Option<&'static str> {
    Some(match acadver {
        "AC1006" => "R10",
        "AC1009" => "R11/R12",
        "AC1012" => "R13",
        "AC1014" => "R14",
        "AC1015" => "2000",
        "AC1018" => "2004",
        "AC1021" => "2007",
        "AC1024" => "2010",
        "AC1027" => "2013",
        "AC1032" => "2018",
        _ => return None,
    })
}

fn version_name(d: &Drawing) -> Option<String> {
    let v = d.header.get("ACADVER").and_then(cadcraft_engine::doc::HVal::as_str)?;
    Some(release_name(v).map_or_else(|| v.to_owned(), |r| format!("AutoCAD {r}")))
}

/// "DWG · AutoCAD 2018" from the file name's extension and the drawing's version.
pub fn format_line(title: &str, version: Option<String>) -> String {
    let ext = title.rsplit_once('.').map(|(_, e)| e.to_ascii_uppercase()).filter(|e| e == "DWG" || e == "DXF");
    match (ext, version) {
        (Some(e), Some(v)) => format!("{e} · {v}"),
        (Some(e), None) => e,
        (None, Some(v)) => v,
        (None, None) => "—".to_owned(),
    }
}

/// The drawing's insertion units: "mm" or "Unspecified".
pub fn unit_line(lang: Lang, insunits: i64) -> String {
    match unit_name(insunits) {
        Some(u) => u.to_owned(),
        None => text(lang, Key::DocUnitsNone).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn releases_are_named() {
        assert_eq!(release_name("AC1032"), Some("2018"));
        assert_eq!(release_name("AC1015"), Some("2000"));
        assert_eq!(release_name("ACXXXX"), None);
    }

    #[test]
    fn the_format_line_joins_extension_and_version() {
        assert_eq!(format_line("a.dwg", Some("AutoCAD 2018".into())), "DWG · AutoCAD 2018");
        assert_eq!(format_line("a.DXF", None), "DXF");
        assert_eq!(format_line("a.txt", None), "—");
        assert_eq!(format_line("Untitled", Some("AutoCAD 2000".into())), "AutoCAD 2000");
    }

    #[test]
    fn the_example_drawing_has_every_row() {
        let d = cadcraft_io::read_dxf(include_bytes!("../../../examples/apartment.dxf")).expect("example reads");
        let r = rows(&d, "apartment.dxf", Lang::En);
        assert!(r.len() >= 6, "{r:?}");
        assert_eq!(r[0].1, "apartment.dxf");
        assert!(r[1].1.starts_with("DXF"));
        assert!(r.iter().any(|(k, v)| k == "Objects" && v.parse::<usize>().is_ok_and(|n| n > 0)));
        assert!(r.iter().any(|(k, _)| k == "Extents"));
    }

    #[test]
    fn units_have_a_fallback() {
        assert_eq!(unit_line(Lang::En, 4), "mm");
        assert_eq!(unit_line(Lang::En, 0), "Unspecified");
        assert_eq!(unit_line(Lang::Ko, 0), "지정 안 됨");
    }
}
