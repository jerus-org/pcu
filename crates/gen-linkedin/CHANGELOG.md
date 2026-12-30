<!-- LTex: Enabled=false -->
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.41] - 2026-12-30

Summary: Changed[1], Dependencies[10]

### Changed

 - refactor: use jiff not chrono in gen-linkedin

### Dependencies

 - Updated dependencies: walkdir 3, reqwest 0.13.6, tokio 1.55.1, thiserror 2.0.27, serde 1.0.230, jiff 1.1.1, serde_json 1.0.157, toml 1.2.3
 - fix(deps): update rust crate serde_json to v1.0.157 [security]

## [0.1.40] - 2026-11-29

No notable changes.

## [0.1.39] - 2026-11-21

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: url 2.5.9, toml 1.2.2

## [0.1.38] - 2026-11-16

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: toml 1.2.1, log 0.4.35

## [0.1.37] - 2026-10-22

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate tokio to 1.54.1

## [0.1.36] - 2026-10-14

Summary: Dependencies[4]

### Dependencies

 - Updated dependencies: tokio 1.53.3, serde_json 1.0.154, toml 1.1.8

## [0.1.35] - 2026-10-01

No notable changes.

## [0.1.34] - 2026-09-30

No notable changes.

## [0.1.33] - 2026-09-28

No notable changes.

## [0.1.32] - 2026-09-24

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate thiserror to 2.0.21

## [0.1.31] - 2026-09-23

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: toml 1.1.6, reqwest 0.13.5

## [0.1.30] - 2026-08-28

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate log to 0.4.34

## [0.1.29] - 2026-08-19

No notable changes.

## [0.1.28] - 2026-08-16

No notable changes.

## [0.1.27] - 2026-08-12

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: toml 1.1.4, thiserror 2.0.20

## [0.1.26] - 2026-07-31

No notable changes.

## [0.1.25] - 2026-07-23

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: toml 1.1.3, tokio 1.53.1, thiserror 2.0.19

## [0.1.24] - 2026-06-26

No notable changes.

## [0.1.23] - 2026-06-26

No notable changes.

## [0.1.22] - 2026-06-23

No notable changes.

## [0.1.21] - 2026-06-22

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate log to 0.4.33

## [0.1.20] - 2026-06-18

No notable changes.

## [0.1.19] - 2026-06-18

No notable changes.

## [0.1.18] - 2026-06-17

No notable changes.

## [0.1.17] - 2026-06-12

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: reqwest 0.13.4, log 0.4.32, serde_json 1.0.150

## [0.1.16] - 2026-05-21

No notable changes.

## [0.1.15] - 2026-05-20

Summary: Added[1], Dependencies[2], Fixed[1]

### Added

 - feat(gen-linkedin): warn when PCU_LINKEDIN_API_VERSION override is stale

### Fixed

 - fix(gen-linkedin): update default API version to 202604

### Dependencies

 - Updated dependencies: tokio 1.52.3, reqwest 0.13.3

## [0.1.14] - 2026-04-18

Summary: Changed[1], Dependencies[1], Fixed[2]

### Fixed

 - fix(gen-linkedin): make LinkedIn-Version header configurable; fix rustls-webpki CVEs
 - fix(gen-linkedin): add LinkedIn-Version header to posts API requests

### Changed

 - refactor(tests): extract helper to reduce test boilerplate in posts

### Dependencies

 - fix(deps): update rust crate tokio to 1.52.1

## [0.1.13] - 2026-04-09

No notable changes.

## [0.1.12] - 2026-04-07

No notable changes.

## [0.1.11] - 2026-04-06

Summary: Added[1], Changed[3], Dependencies[3], Fixed[2]

### Added

 - feat(linkedin): add draft and post subcommands

### Fixed

 - fix(gen-linkedin): use workspace deps for reqwest and wiremock
 - fix(gen-linkedin): remove trailing blank line in test module

### Changed

 - refactor(gen-linkedin): redesign with serde frontmatter and validation
 - refactor(gen-linkedin): parameterise frontmatter helpers by section name
 - refactor(gen-linkedin): extract publish_one to reduce cognitive complexity

### Dependencies

 - Updated dependencies: tokio 1.51.0, toml 1.1.2, reqwest 0.13.2

## [0.1.10] - 2026-03-28

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate toml to 1.1.0

## [0.1.9] - 2026-03-19

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate toml to 1.0.7

## [0.1.8] - 2026-03-12

No notable changes.

## [0.1.7] - 2026-03-11

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: tempfile 3.27.0, toml 1.0.6

## [0.1.6] - 2026-03-10

No notable changes.

## [0.1.5] - 2026-03-09

No notable changes.

## [0.1.4] - 2026-03-06

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate toml to 1.0.4

## [0.1.3] - 2026-03-03

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate tokio to 1.50.0

## [0.1.2] - 2026-02-28

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate tempfile to 3.26.0

## [0.1.1] - 2026-02-23

Summary: Dependencies[11]

### Dependencies

 - Updated dependencies: toml 1.0.3, tempfile 3.25.0, reqwest 0.13.2, tokio 1.49.0, url 2.5.8, thiserror 2.0.18, serde_json 1.0.149

## [0.1.0] - 2026-01-10

Summary: Added[2], Dependencies[70], Fixed[3], Security[1]

### Added

 - feat: add per-crate release workflow with independent versioning
 - ✨ feat(linkedin): add gen-linkedin client crate (Posts API)

### Fixed

 - fix: use NEW_VERSION env var in release hooks
 - fix: redirect error messages to stderr in release hooks
 - fix: address SonarQube shell script code smells

### Security

 - 🔒 fix(security): replace httpmock with wiremock to avoid async-std advisory (RUSTSEC-2025-0052)

### Dependencies

 - Updated dependencies: tempfile 3.24.0, wiremock 0.6.5, toml 0.9.10, serde_json 1.0.147, reqwest 0.12.28, log 0.4.29, tokio 1.48.0, thiserror 2.0.17, serde 1.0.228, url 2.5.7

[0.1.41]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.40...gen-linkedin-v0.1.41
[0.1.40]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.39...gen-linkedin-v0.1.40
[0.1.39]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.38...gen-linkedin-v0.1.39
[0.1.38]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.37...gen-linkedin-v0.1.38
[0.1.37]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.36...gen-linkedin-v0.1.37
[0.1.36]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.35...gen-linkedin-v0.1.36
[0.1.35]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.34...gen-linkedin-v0.1.35
[0.1.34]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.33...gen-linkedin-v0.1.34
[0.1.33]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.32...gen-linkedin-v0.1.33
[0.1.32]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.31...gen-linkedin-v0.1.32
[0.1.31]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.30...gen-linkedin-v0.1.31
[0.1.30]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.29...gen-linkedin-v0.1.30
[0.1.29]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.28...gen-linkedin-v0.1.29
[0.1.28]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.27...gen-linkedin-v0.1.28
[0.1.27]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.26...gen-linkedin-v0.1.27
[0.1.26]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.25...gen-linkedin-v0.1.26
[0.1.25]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.24...gen-linkedin-v0.1.25
[0.1.24]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.23...gen-linkedin-v0.1.24
[0.1.23]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.22...gen-linkedin-v0.1.23
[0.1.22]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.21...gen-linkedin-v0.1.22
[0.1.21]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.20...gen-linkedin-v0.1.21
[0.1.20]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.19...gen-linkedin-v0.1.20
[0.1.19]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.18...gen-linkedin-v0.1.19
[0.1.18]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.17...gen-linkedin-v0.1.18
[0.1.17]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.16...gen-linkedin-v0.1.17
[0.1.16]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.15...gen-linkedin-v0.1.16
[0.1.15]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.14...gen-linkedin-v0.1.15
[0.1.14]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.13...gen-linkedin-v0.1.14
[0.1.13]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.12...gen-linkedin-v0.1.13
[0.1.12]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.11...gen-linkedin-v0.1.12
[0.1.11]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.10...gen-linkedin-v0.1.11
[0.1.10]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.9...gen-linkedin-v0.1.10
[0.1.9]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.8...gen-linkedin-v0.1.9
[0.1.8]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.7...gen-linkedin-v0.1.8
[0.1.7]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.6...gen-linkedin-v0.1.7
[0.1.6]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.5...gen-linkedin-v0.1.6
[0.1.5]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.4...gen-linkedin-v0.1.5
[0.1.4]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.3...gen-linkedin-v0.1.4
[0.1.3]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.2...gen-linkedin-v0.1.3
[0.1.2]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.1...gen-linkedin-v0.1.2
[0.1.1]: https://github.com/jerus-org/pcu/compare/gen-linkedin-v0.1.0...gen-linkedin-v0.1.1
[0.1.0]: https://github.com/jerus-org/pcu/releases/tag/gen-linkedin-v0.1.0

