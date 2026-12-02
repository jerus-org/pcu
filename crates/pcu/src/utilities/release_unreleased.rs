use keep_a_changelog::{Changelog, NaiveDate, Version};

use crate::Error;

pub trait ReleaseUnreleased {
    fn release_unreleased(&mut self, version: &str) -> Result<(), Error>;
}

impl ReleaseUnreleased for Changelog {
    /// Release unreleased section with the version number specified and add
    /// a compare link for the new release to the PRLog
    fn release_unreleased(&mut self, version: &str) -> Result<(), Error> {
        let url = self.url();
        log::debug!("Changelog url: {url:?}");

        let anchor = version.to_string();
        log::debug!("anchor: {anchor:?}");
        let repo_url = self.url().clone().unwrap();

        let url = format!(
            "{}/compare/{}..{}",
            repo_url,
            self.releases()
                .get(1)
                .map(|r| {
                    r.version()
                        .clone()
                        .unwrap_or_else(|| Version::new(0, 0, 0))
                        .to_string()
                })
                .unwrap_or_else(|| "0.0.0".to_string()),
            anchor
        );

        log::debug!("url: {url:?}");

        let Some(unreleased) = self.get_unreleased_mut() else {
            return Err(Error::NoUnreleasedSection);
        };

        let version = Version::parse(version).map_err(|e| Error::InvalidVersion(e.to_string()))?;

        log::debug!("version: {version:?}");
        unreleased.set_version(version);

        let now = jiff::tz::TimeZone::UTC
            .to_datetime(jiff::Timestamp::now())
            .date();
        let today = NaiveDate::from_ymd_opt(
            i32::from(now.year()),
            now.month().unsigned_abs().into(),
            now.day().unsigned_abs().into(),
        );

        log::debug!("today: {today:?}");
        if let Some(today) = today {
            unreleased.set_date(today);
        };

        log::debug!("unreleased: {unreleased:?}");

        self.add_link(anchor, url);

        Ok(())
    }
}

//test module
#[cfg(test)]
mod tests {
    use std::fs;

    use keep_a_changelog::ChangelogParseOptions;
    use log::LevelFilter;

    use super::*;
    use crate::Error;

    fn get_test_logger() {
        let mut builder = env_logger::Builder::new();
        builder.filter(None, LevelFilter::Debug);
        builder.format_timestamp_secs().format_module_path(false);
        let _ = builder.try_init();
    }

    #[allow(dead_code)]
    fn are_the_same(file_a: &str, file_b: &str) -> Result<bool, Error> {
        let file_a_contents = fs::read_to_string(file_a)?;
        let file_b_contents = fs::read_to_string(file_b)?;

        if file_a_contents.len() != file_b_contents.len() {
            return Ok(false);
        }

        let a_lines: Vec<_> = file_a_contents.lines().collect();
        let b_lines: Vec<_> = file_b_contents.lines().collect();

        if a_lines.len() != b_lines.len() {
            return Ok(false);
        }

        for (a, b) in a_lines.iter().zip(b_lines.iter()) {
            if a != b {
                return Ok(false);
            }
        }

        Ok(true)
    }

    #[test]
    fn test_release_unreleased_creates_unreleased_section() -> Result<(), Error> {
        get_test_logger();

        let original_path = "tests/data/release_prlog.md";

        // setup

        let opts = ChangelogParseOptions {
            url: Some("https://github.com/jerus-org/ci-container".to_string()),
            head: Some("main".to_string()),
            tag_prefix: None,
        };

        let mut prlog = Changelog::parse_from_file(original_path, Some(opts))
            .map_err(|e| Error::KeepAChangelog(e.to_string()))?;
        let new_version = "0.1.2";

        let total_releases = prlog.releases().len();
        log::debug!("total_releases: {total_releases:?}");

        // test
        prlog.release_unreleased(new_version).unwrap();

        // verify

        let releases = prlog.releases();
        log::debug!("releases: {releases:?}");

        let new_latest_version = releases
            .first()
            .map(|r| {
                r.version()
                    .clone()
                    .unwrap_or_else(|| Version::new(0, 0, 0))
                    .to_string()
            })
            .unwrap_or_else(|| "0.0.0".to_string());

        log::debug!("new_latest_version: {new_latest_version:?}");

        assert_eq!(total_releases, releases.len());
        assert!(prlog.get_unreleased().is_none());
        assert_eq!(new_latest_version, new_version);

        Ok(())
    }
    #[test]
    fn test_release_unreleased_dates_release_with_utc_today() -> Result<(), Error> {
        let opts = ChangelogParseOptions {
            url: Some("https://github.com/jerus-org/ci-container".to_string()),
            head: Some("main".to_string()),
            tag_prefix: None,
        };
        let mut prlog = Changelog::parse_from_file("tests/data/release_prlog.md", Some(opts))
            .map_err(|e| Error::KeepAChangelog(e.to_string()))?;

        let (result, allowed) = crate::test_clock::bracket(|| prlog.release_unreleased("0.1.2"));
        result?;

        let date = prlog
            .releases()
            .first()
            .and_then(|r| r.date().map(|d| d.to_string()))
            .expect("released section has a date");
        assert!(allowed.contains(&date), "{date} not in {allowed:?}");

        Ok(())
    }
}
