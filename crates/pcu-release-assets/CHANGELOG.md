<!-- LTex: Enabled=false -->
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.11] - 2026-12-30

Summary: Dependencies[11]

### Dependencies

 - Updated dependencies: walkdir 3, reqwest 0.13.6, tokio 1.55.1, thiserror 2.0.27, serde 1.0.230, octocrab 0.55.7, aws-lc-rs 1.20.0, serde_json 1.0.157, http 1.6.0
 - fix(deps): update rust crate serde_json to v1.0.157 [security]

## [0.1.10] - 2026-11-29

Summary: Fixed[1]

### Fixed

 - fix: replace a release asset with a valid delete

## [0.1.9] - 2026-11-21

No notable changes.

## [0.1.8] - 2026-11-16

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: aws-lc-rs 1.19.0, octocrab 0.54.9, log 0.4.35

## [0.1.7] - 2026-10-22

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: octocrab 0.54.5, tokio 1.54.1

## [0.1.6] - 2026-10-14

Summary: Dependencies[7], Fixed[1]

### Fixed

 - fix: adopt octocrab exported EncodingKey

### Dependencies

 - Updated dependencies: tokio 1.53.3, octocrab 0.54.4, serde_json 1.0.154, aws-lc-rs 1.18.2

## [0.1.5] - 2026-10-01

Summary: Fixed[2]

### Fixed

 - fix: authenticate App-installation asset uploads
 - fix: keep GitHub's reason in asset upload errors

## [0.1.4] - 2026-09-28

No notable changes.

## [0.1.3] - 2026-09-24

Summary: Dependencies[1], Fixed[2]

### Fixed

 - fix: address code-review findings on lazy client
 - fix: defer Octocrab construction past runtime

### Dependencies

 - fix(deps): update rust crate thiserror to 2.0.21

## [0.1.2] - 2026-09-23

Summary: Dependencies[2]

### Dependencies

 - fix(deps): update rust crate reqwest to 0.13.5
 - chore(deps): replace octocrate with octocrab

## [0.1.1] - 2026-08-28

Summary: Added[2], Dependencies[1], Fixed[2]

### Added

 - feat: unauthenticated download_release_asset
 - feat: headless release-asset writer

### Fixed

 - fix: delegate upload/publish to writer
 - fix: dedupe ReleaseAssetClient/Writer new()

### Dependencies

 - fix(deps): update rust crate log to 0.4.34

## [0.1.0] - 2026-08-19

Summary: Added[1], Dependencies[78], Fixed[1]

### Added

 - feat: add pcu-release-assets crate

### Fixed

 - fix: address PR #1052 review feedback

### Dependencies

 - Updated dependencies: thiserror 2.0.20, base64 0.23.1, tokio 1.53.1, log 0.4.33, reqwest 0.13.4, serde_json 1.0.150, gql_client 1.1.0, wiremock 0.6.5, serde 1.0.228, octocrab 0.39.0

[0.1.11]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.10...pcu-release-assets-v0.1.11
[0.1.10]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.9...pcu-release-assets-v0.1.10
[0.1.9]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.8...pcu-release-assets-v0.1.9
[0.1.8]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.7...pcu-release-assets-v0.1.8
[0.1.7]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.6...pcu-release-assets-v0.1.7
[0.1.6]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.5...pcu-release-assets-v0.1.6
[0.1.5]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.4...pcu-release-assets-v0.1.5
[0.1.4]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.3...pcu-release-assets-v0.1.4
[0.1.3]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.2...pcu-release-assets-v0.1.3
[0.1.2]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.1...pcu-release-assets-v0.1.2
[0.1.1]: https://github.com/jerus-org/pcu/compare/pcu-release-assets-v0.1.0...pcu-release-assets-v0.1.1
[0.1.0]: https://github.com/jerus-org/pcu/releases/tag/pcu-release-assets-v0.1.0

