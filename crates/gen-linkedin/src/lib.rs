#![forbid(unsafe_code)]
#![warn(missing_docs, rust_2018_idioms)]
#![warn(clippy::all, rustdoc::broken_intra_doc_links)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc = include_str!("../README.md")]

//! gen-linkedin: LinkedIn draft generation and post publishing for CI usage.
//!
//! This crate provides two main capabilities:
//!
//! 1. **Draft generation** — scan Zola/Hugo blog posts for a `[linkedin]`
//!    frontmatter section, build staged `.linkedin` JSON files, and stamp the
//!    source frontmatter with a creation date (idempotent).
//!
//! 2. **Post publishing** — read staged `.linkedin` files, publish each as a
//!    LinkedIn text post via the Posts API, write a `published` date back into
//!    the source frontmatter, and delete the draft file.
//!
//! # Frontmatter convention
//!
//! A blog post opts in by adding a `[linkedin]` section to its TOML
//! frontmatter:
//!
//! ```toml
//! [linkedin]
//! description_file = "linkedin.md"   # preferred for long posts
//! # description = "Short inline text is also accepted."
//! ```
//!
//! The post text must be **author-written** and is not derived from any other
//! frontmatter field. LinkedIn posts are validated against
//! [`LINKEDIN_POST_MAX_CHARS`] (including the appended post link).
//!
//! # Authentication
//!
//! Callers supply a LinkedIn access token and author URN directly. Token
//! acquisition (OAuth 2.0) is outside the scope of this crate. See
//! [`auth::StaticTokenProvider`] for the simple bearer-token provider used
//! in CI contexts.

/// Token providers for bearer tokens used to authenticate with LinkedIn.
pub mod auth;
/// Base HTTP client wrapper shared by feature modules.
pub mod client;
/// LinkedIn draft generation from blog post frontmatter.
pub mod draft;
/// Error types returned by this crate.
pub mod error;
/// Serde-based frontmatter types for the `[linkedin]` TOML section.
pub mod frontmatter;
mod frontmatter_writeback;
/// LinkedIn post publishing from staged draft files.
pub mod post;
/// LinkedIn Posts API (REST) support.
#[cfg(feature = "posts")]
pub mod posts;

pub use crate::{
    draft::{Draft, DraftError, LinkedinFile, LINKEDIN_POST_MAX_CHARS},
    error::Error,
    frontmatter::{FrontMatter, LinkedIn},
    post::{Post, PostError},
};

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
