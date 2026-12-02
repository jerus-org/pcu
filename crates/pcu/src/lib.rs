mod cli;
mod client;
mod error;
mod ops;
mod pr_title;
mod utilities;
mod workspace;

#[cfg(feature = "bsky")]
pub use cli::BskyExit;
#[cfg(feature = "linkedin")]
pub use cli::LinkedInExit;
pub use cli::{CIExit, Cli, Commands};
pub use client::Client;
pub use error::{Error, GraphQLWrapper};
pub use ops::{
    export_ci_branch, import_gpg_key, write_ci_branch_export, write_ci_checkout_env, GitOps,
    MakeRelease, Sign, SignConfig, UpdateFromPr,
};
pub use pr_title::PrTitle;
pub use workspace::{Package, Workspace};

#[cfg(test)]
mod git2_build_features {
    //! Guards the linked libgit2 build features. `git2` 0.21 changed its
    //! default features to `[]` (0.20 defaulted to `["ssh", "https"]`), so a
    //! bare `git2 = "0.21"` builds libgit2 WITHOUT a TLS backend — any HTTPS
    //! git operation then fails at runtime with
    //! `there is no TLS stream available; class=Ssl (16)` (pcu
    //! checkout/pr/push). These tests fail fast at build/test time if the
    //! features regress again.

    #[test]
    fn libgit2_has_https_support() {
        assert!(
            git2::Version::get().https(),
            "linked libgit2 has no HTTPS/TLS backend — pcu's HTTPS git operations \
             (checkout/pr/push) will fail with 'there is no TLS stream available'. \
             Ensure the `git2` dependency enables the `https` feature (git2 0.21 \
             dropped it from the default feature set)."
        );
    }

    #[test]
    fn libgit2_has_ssh_support() {
        assert!(
            git2::Version::get().ssh(),
            "linked libgit2 has no SSH backend — SSH git remotes will fail. \
             Ensure the `git2` dependency enables the `ssh` feature (git2 0.21 \
             dropped it from the default feature set)."
        );
    }
}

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
