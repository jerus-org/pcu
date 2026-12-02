#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(rustdoc_missing_doc_code_examples))]
#![cfg_attr(docsrs, warn(rustdoc::invalid_codeblock_attributes))]

//! # Gen-bsky - Bluesky Blog Post Generator
#![cfg_attr(docsrs, doc = include_str!("../docs/lib.md"))]

/// Default bluesky post directory.
pub const BSKY_DIR: &str = "bluesky";
/// Default referrer directory.
pub const REFERRER_DIR: [&str; 2] = ["static", "s"];
/// Default blog directory.
pub const BLOG_DIR: [&str; 2] = ["content", "blog"];

mod draft;
mod frontmatter_writeback;
pub use draft::{Draft, DraftError};
mod post;
pub use post::{Post, PostError};
mod util;

mod capitalise;
pub(crate) use capitalise::Capitalise;

/// Date oracle for tests, independent of any date-time crate.
#[cfg(test)]
pub(crate) mod test_clock {
    use std::time::{SystemTime, UNIX_EPOCH};

    fn utc_today() -> String {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_secs();
        // Days since 1970-01-01 to a civil date (proleptic Gregorian).
        let z = (secs / 86_400) as i64 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        format!("{year:04}-{month:02}-{day:02}")
    }

    /// Run `f` and return its result with the UTC dates read before and after,
    /// so a midnight rollover during `f` cannot fail a test.
    pub(crate) fn bracket<T>(f: impl FnOnce() -> T) -> (T, [String; 2]) {
        let before = utc_today();
        let out = f();
        (out, [before, utc_today()])
    }
}
