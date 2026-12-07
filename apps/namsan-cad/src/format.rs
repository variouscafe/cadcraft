//! Small text formatters for the recent-files list: sizes and "how long ago".

use crate::strings::Lang;

/// `1536` -> `1.5 KB`; always at most one decimal.
pub fn size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let b = bytes as f64;
    if b < KB {
        format!("{bytes} B")
    } else if b < KB * KB {
        format!("{:.0} KB", b / KB)
    } else if b < KB * KB * KB {
        format!("{:.1} MB", b / (KB * KB))
    } else {
        format!("{:.1} GB", b / (KB * KB * KB))
    }
}

/// How long ago `then_ms` was at `now_ms`: "just now", "5 min ago", "3 h ago", "2 days ago", and
/// beyond a month the plain date (`2026-11-02`).
pub fn ago(lang: Lang, now_ms: u64, then_ms: u64) -> String {
    let secs = now_ms.saturating_sub(then_ms) / 1000;
    let (mins, hours, days) = (secs / 60, secs / 3600, secs / 86_400);
    let ko = lang == Lang::Ko;
    if secs < 60 {
        (if ko { "방금" } else { "just now" }).to_owned()
    } else if hours < 1 {
        if ko { format!("{mins}분 전") } else { format!("{mins} min ago") }
    } else if days < 1 {
        if ko { format!("{hours}시간 전") } else { format!("{hours} h ago") }
    } else if days < 31 {
        if ko { format!("{days}일 전") } else if days == 1 { "1 day ago".to_owned() } else { format!("{days} days ago") }
    } else {
        date(then_ms / 1000)
    }
}

/// `YYYY-MM-DD` (UTC) of a Unix time in seconds.
fn date(unix_secs: u64) -> String {
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = (unix_secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The version shown in the About sheet: the Android `versionName` (the build script passes it
/// as `NAMSAN_VERSION`), else this crate's version (desktop builds and tests).
pub const APP_VERSION: &str = match option_env!("NAMSAN_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(size(10), "10 B");
        assert_eq!(size(2048), "2 KB");
        assert_eq!(size(5 * 1024 * 1024 + 512 * 1024), "5.5 MB");
        assert_eq!(size(3 << 30), "3.0 GB");
    }

    #[test]
    fn ago_steps() {
        let now = 1_000_000_000_000;
        assert_eq!(ago(Lang::En, now, now - 5_000), "just now");
        assert_eq!(ago(Lang::Ko, now, now - 5_000), "방금");
        assert_eq!(ago(Lang::En, now, now - 5 * 60_000), "5 min ago");
        assert_eq!(ago(Lang::Ko, now, now - 3 * 3_600_000), "3시간 전");
        assert_eq!(ago(Lang::En, now, now - 86_400_000), "1 day ago");
        assert_eq!(ago(Lang::Ko, now, now - 2 * 86_400_000), "2일 전");
        // A time in the future (clock change) reads as just now.
        assert_eq!(ago(Lang::En, now, now + 9_000), "just now");
    }

    #[test]
    fn old_files_show_the_date() {
        // 2026-11-02 00:00:00 UTC
        assert_eq!(date(1_793_577_600), "2026-11-02");
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(951_782_400), "2000-02-29");
    }
}
