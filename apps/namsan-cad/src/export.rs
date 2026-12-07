//! Exporting for the share sheet: the current view as a PNG, the drawing as a PDF. The rendering
//! is the engine's (`cadcraft_io::png_framed`, `cadcraft_io::pdf`), run on a worker thread with a
//! clone of the drawing; the result is a file in the app-private `share/` folder, which the
//! platform layer hands to the system share sheet. Pure `std` apart from those, so it is tested on
//! the desktop.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Instant;

use cadcraft_engine::View;
use cadcraft_engine::doc::{Drawing, Space};
use cadcraft_geom::{Bounds2, Vec2};
use cadcraft_io::PdfOptions;

/// Longest edge of the exported image, in pixels.
pub const MAX_EDGE: u32 = 4096;
/// The image is rendered at this multiple of the on-screen size (at most), as the SPEC allows.
pub const SCALE: f32 = 2.0;
/// Longest file name stem kept.
const STEM_MAX: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Png,
    Pdf,
}

impl Kind {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Pdf => "pdf",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Pdf => "application/pdf",
        }
    }
}

/// The share file name for a drawing titled `title`: `plan.dwg` -> `plan.png`; characters a file
/// system or a share target may choke on become `_`.
pub fn file_name(title: &str, kind: Kind) -> String {
    let stem = Path::new(title.trim()).file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let clean: String = stem.chars().map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { '_' } else { c }).take(STEM_MAX).collect();
    let clean = clean.trim().trim_matches('.').to_owned();
    let clean = if clean.is_empty() { "drawing".to_owned() } else { clean };
    format!("{clean}.{}", kind.ext())
}

/// The model-space rectangle the canvas shows: `view` (centre and height) at the canvas's aspect
/// ratio `width / height`. The view's twist is not applied (an export is always upright).
pub fn view_window(view: View, aspect: f64) -> Option<Bounds2> {
    if !(view.height.is_finite() && view.height > 0.0 && aspect.is_finite() && aspect > 0.0) {
        return None;
    }
    let (w, h) = (view.height * aspect, view.height);
    let half = Vec2::new(w * 0.5, h * 0.5);
    Some(Bounds2 { min: view.center - half, max: view.center + half })
}

/// The pixel size of the image for a canvas of `w` x `h` physical pixels: twice that, the long
/// edge capped at [`MAX_EDGE`], never below 1.
pub fn image_size(w: f32, h: f32) -> (u32, u32) {
    let (w, h) = (w.max(1.0) * SCALE, h.max(1.0) * SCALE);
    let k = (MAX_EDGE as f32 / w.max(h)).min(1.0);
    (((w * k).round() as u32).max(1), ((h * k).round() as u32).max(1))
}

/// What to render.
pub struct Job {
    pub kind: Kind,
    pub drawing: std::sync::Arc<Drawing>,
    pub space: Space,
    /// The part of the space the PNG shows (the PDF always fits the whole drawing).
    pub window: Option<Bounds2>,
    pub size: (u32, u32),
    pub title: String,
}

/// Render `job` to the bytes of the file.
pub fn render(job: &Job) -> Result<Vec<u8>, String> {
    match job.kind {
        Kind::Png => png_paper(&job.drawing, &job.space, job.size, job.window),
        Kind::Pdf => {
            let opts = PdfOptions { compress: true, title: job.title.clone(), ..PdfOptions::default() };
            cadcraft_io::pdf(&job.drawing, &job.space, &opts).map_err(|e| e.to_string())
        }
    }
}

/// The PNG the same way `cadcraft_io::png_framed` renders it, but on white paper like the PDF
/// (the engine's default raster background is the dark canvas). Colours that would vanish on
/// white (white, light grey) are drawn dark by the rasteriser's `display_rgb`, as in the PDF.
fn png_paper(drawing: &Drawing, space: &Space, size: (u32, u32), window: Option<Bounds2>) -> Result<Vec<u8>, String> {
    let options = cadcraft_render::Options { transparency: true, ..cadcraft_render::Options::default() };
    let mut list = cadcraft_render::build(drawing, space, &options);
    // Light inks (yellow, cyan, light green) are unreadable on white: darken them, keep the hue.
    for prim in &mut list.prims {
        prim.color = paper_ink(prim.color);
    }
    let view = cadcraft_io::png_view(&list.bounds, size.0, size.1, window);
    let raster = cadcraft_render::raster::RasterOptions { background: PAPER, ..cadcraft_render::raster::RasterOptions::default() };
    cadcraft_render::raster::render_png(&list, &view, &raster).ok_or_else(|| "render failed".to_owned())
}

/// Highest luminance an ink keeps on white paper (0..1). Index 7 and black are not affected:
/// the rasteriser already draws colour 7 black on a light background.
const PAPER_MAX_LUMA: f64 = 0.42;

/// `c` scaled down to at most [`PAPER_MAX_LUMA`], same hue; darker colours are unchanged.
pub fn paper_ink(c: cadcraft_color::Rgb) -> cadcraft_color::Rgb {
    let luma = c.luma();
    if luma <= PAPER_MAX_LUMA {
        return c;
    }
    let k = PAPER_MAX_LUMA / luma;
    let scale = |v: u8| (f64::from(v) * k).round().clamp(0.0, 255.0) as u8;
    cadcraft_color::Rgb(scale(c.0), scale(c.1), scale(c.2))
}

/// The paper colour of PNG exports.
const PAPER: cadcraft_color::Rgb = cadcraft_color::Rgb(255, 255, 255);

/// A finished export.
pub struct Ready {
    pub kind: Kind,
    pub path: PathBuf,
    pub name: String,
}

struct Running {
    kind: Kind,
    started: Instant,
    rx: Receiver<Result<Ready, String>>,
}

/// The export in progress, if any (one at a time).
pub struct Exports {
    dir: PathBuf,
    running: Option<Running>,
}

impl Exports {
    /// `root` is the app-private folder; files go to `root/share/`.
    pub fn new(root: &Path) -> Self {
        Self { dir: root.join("share"), running: None }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The kind being prepared and for how many seconds.
    pub fn busy(&self) -> Option<(Kind, f32)> {
        self.running.as_ref().map(|r| (r.kind, r.started.elapsed().as_secs_f32()))
    }

    /// Render `job` on a worker thread; `wake` is called when it finishes. Ignored while another
    /// export runs.
    pub fn start(&mut self, job: Job, wake: impl FnOnce() + Send + 'static) {
        if self.running.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let dir = self.dir.clone();
        let kind = job.kind;
        let spawned = std::thread::Builder::new().name("namsan-export".into()).spawn(move || {
            let _ = tx.send(write(&dir, &job));
            wake();
        });
        match spawned {
            Ok(_) => self.running = Some(Running { kind, started: Instant::now(), rx }),
            Err(e) => log::warn!("could not start the export thread: {e}"),
        }
    }

    /// The finished export, once (an error is the message to log).
    pub fn poll(&mut self) -> Option<Result<Ready, String>> {
        let r = self.running.as_ref()?;
        match r.rx.try_recv() {
            Ok(done) => {
                self.running = None;
                Some(done)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.running = None;
                Some(Err("the export thread ended without a result".into()))
            }
        }
    }
}

/// Render and write the file; the folder holds only this export afterwards (old shares go).
fn write(dir: &Path, job: &Job) -> Result<Ready, String> {
    let bytes = render(job)?;
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let name = file_name(&job.title, job.kind);
    let path = dir.join(&name);
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(Ready { kind: job.kind, path, name })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_inks_darken_and_dark_ones_stay() {
        use cadcraft_color::Rgb;
        for light in [Rgb(255, 255, 0), Rgb(0, 255, 255), Rgb(0, 255, 0), Rgb(255, 255, 255), Rgb(200, 200, 200)] {
            let dark = paper_ink(light);
            assert!(dark.luma() <= PAPER_MAX_LUMA + 0.01, "{light:?} -> {dark:?}");
            assert!(dark.luma() > 0.2, "{light:?} stays visible");
        }
        assert_eq!(paper_ink(Rgb(255, 0, 0)), Rgb(255, 0, 0));
        assert_eq!(paper_ink(Rgb(0, 0, 255)), Rgb(0, 0, 255));
        assert_eq!(paper_ink(Rgb(0, 0, 0)), Rgb(0, 0, 0));
        // Hue kept: yellow stays red = green > blue.
        let y = paper_ink(Rgb(255, 255, 0));
        assert!(y.0 == y.1 && y.2 == 0);
    }

    #[test]
    fn names_keep_the_stem_and_swap_the_extension() {
        assert_eq!(file_name("plan.dwg", Kind::Png), "plan.png");
        assert_eq!(file_name("My Plan v2.DXF", Kind::Pdf), "My Plan v2.pdf");
        assert_eq!(file_name("a/b:c*.dwg", Kind::Png), "b_c_.png");
        assert_eq!(file_name("", Kind::Pdf), "drawing.pdf");
        assert_eq!(file_name("   ", Kind::Png), "drawing.png");
        assert_eq!(file_name("도면 1층.dwg", Kind::Png), "도면 1층.png");
        assert!(file_name(&"x".repeat(500), Kind::Png).len() < 70);
    }

    #[test]
    fn the_window_is_the_view_at_the_canvas_aspect() {
        let v = View { center: Vec2::new(10.0, 20.0), height: 8.0, twist: 0.0 };
        let w = view_window(v, 0.5).expect("window");
        assert_eq!((w.min.x, w.max.x, w.min.y, w.max.y), (8.0, 12.0, 16.0, 24.0));
        assert!(view_window(View { height: 0.0, ..v }, 1.0).is_none());
        assert!(view_window(v, f64::NAN).is_none());
    }

    #[test]
    fn the_image_is_twice_the_screen_within_the_cap() {
        assert_eq!(image_size(1080.0, 1800.0), (2160, 3600));
        let (w, h) = image_size(3000.0, 1500.0);
        assert_eq!((w, h), (4096, 2048));
        assert_eq!(image_size(0.0, 0.0), (2, 2));
    }

    #[test]
    fn a_sample_renders_to_png_and_pdf_and_lands_in_the_share_folder() {
        let drawing = cadcraft_io::read_dxf(include_bytes!("../../../examples/apartment.dxf")).expect("example reads");
        let window = view_window(View { center: Vec2::new(0.0, 0.0), height: 10.0, twist: 0.0 }, 1.5);
        let mut job = Job { kind: Kind::Png, drawing: std::sync::Arc::new(drawing), space: Space::Model, window, size: (300, 200), title: "apartment.dxf".into() };
        let png = render(&job).expect("png");
        assert_eq!(&png[..4], b"\x89PNG");
        // White paper like the PDF: the corner pixel is white, not the dark canvas.
        let raster = cadcraft_io::raster::decode(&png).expect("png decodes");
        assert_eq!(raster.pixel(0, 0), Some([255, 255, 255, 255]), "paper background");
        // A layout (paper space) renders too, through the same call.
        let layout = Job { kind: Kind::Png, drawing: job.drawing.clone(), space: Space::Paper("Layout1".into()), window: None, size: (200, 150), title: String::new() };
        assert_eq!(&render(&layout).expect("layout png")[..4], b"\x89PNG");
        job.kind = Kind::Pdf;
        let pdf = render(&job).expect("pdf");
        assert_eq!(&pdf[..5], b"%PDF-");
        let root = std::env::temp_dir().join(format!("namsan-export-{}", std::process::id()));
        let mut ex = Exports::new(&root);
        let (tx, rx) = channel();
        ex.start(job, move || {
            let _ = tx.send(());
        });
        assert!(ex.busy().is_some());
        assert!(rx.recv_timeout(std::time::Duration::from_secs(60)).is_ok());
        let ready = ex.poll().expect("done").expect("ok");
        assert_eq!(ready.name, "apartment.pdf");
        assert!(ready.path.is_file());
        assert!(ex.busy().is_none() && ex.poll().is_none());
        let _ = std::fs::remove_dir_all(&root);
    }
}
