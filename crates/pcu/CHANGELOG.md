<!-- LTex: Enabled=false -->
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.7.1] - 2026-12-30

Summary: Changed[2], Dependencies[24], Security[1]

### Changed

 - refactor: replace git2_credentials with own handler
 - refactor: use jiff not chrono in pcu

### Security

 - fix(deps): update git2 to 0.22.0

### Dependencies

 - Updated dependencies: walkdir 3, uuid 1.30.0, sigstore 0.16.0, reqwest 0.13.6, openidconnect 4.1.1, tokio 1.55.1, thiserror 2.0.27, serde 1.0.230, octocrab 0.55.7, jiff 1.1.1, env_logger 0.11.13, base62 2.3.0, aws-lc-rs 1.20.0, unicode-segmentation 1.14.0, serde_json 1.0.157, toml 1.2.3, sha2 0.11.3, rstest 0.29.1, owo-colors 4.4.2, link-bridge 0.2.10, clap 4.6.10
 - fix(deps): update rust crate serde_json to v1.0.157 [security]

## [0.7.0] - 2026-11-29

Summary: Breaking Changes[1], Changed[1], Dependencies[2], Fixed[3]

### Breaking Changes

 - feat!: allow only bots in the allow list
   a pcu.toml with an allow entry for a person is refused
   and fails every verify run. Run `pcu verify-signatures --check-policy`
   with this version and remove such entries before upgrading.

### Fixed

 - fix: read the policy when the checkout is a partial clone
 - fix: authenticate fetches and never wait for a prompt in CI
 - fix: replace a release asset with a valid delete

### Changed

 - refactor: build generic GitHub routes with api_route

### Dependencies

 - Updated dependencies: rstest 0.29.0, sigstore 0.15.1

## [0.6.42] - 2026-11-21

Summary: Added[4], Dependencies[7], Fixed[1]

### Added

 - feat: warn about an allow entry for a trusted identity
 - feat: add verify-signatures --check-policy
 - feat: list collaborators with a read-only token
 - feat: read with a GitHub App in verify-signatures; drop the write token from test-verify-signatures

### Fixed

 - fix: say why the App installation lookup failed

### Dependencies

 - Updated dependencies: url 2.5.9, toml 1.2.2, env_logger 0.11.12, clap 4.6.9, uuid 1.29.3, regex 1.13.2

## [0.6.41] - 2026-11-16

Summary: Added[3], Dependencies[7], Fixed[7]

### Added

 - feat: import allow-listed keys so their signatures can be verified
 - feat: verify-signatures allow list and hard stop for external contributors
 - feat: checkout needs no GitHub credentials and exports CIRCLE_SHA1

### Fixed

 - fix: say why a GitHub App private key is unusable, not that it is missing
 - fix: bind web-flow allow entries to the PR opener; separate --policy-ref; post comment before failing
 - fix: harden verify-signatures output and trust inputs
 - fix: match trusted author emails case-insensitively; keep fork PRs out of the branch-built verify job
 - fix: fetch collaborators' GPG keys with an absolute route
 - fix: verify-signatures must not fail open or misreport untrusted authors; add agent signing script
 - fix: address review findings on checkout env export

### Dependencies

 - Updated dependencies: toml 1.2.1, openidconnect 4.1.0, aws-lc-rs 1.19.0, octocrab 0.54.9, log 0.4.35, link-bridge 0.2.8, uuid 1.29.2

## [0.6.40] - 2026-10-22

Summary: Changed[1], Dependencies[4], Fixed[1]

### Fixed

 - fix: report gpg's own error when it exits early

### Changed

 - refactor: extract GpgSigner from commit_staged

### Dependencies

 - Updated dependencies: rstest 0.28.0, octocrab 0.54.5, kdeets 0.1.34, tokio 1.54.1

## [0.6.39] - 2026-10-14

Summary: Dependencies[11], Fixed[1]

### Fixed

 - fix: adopt octocrab exported EncodingKey

### Dependencies

 - Updated dependencies: tokio 1.53.3, octocrab 0.54.4, serde_json 1.0.154, aws-lc-rs 1.18.2, sha2 0.11.1, uuid 1.28.0, toml 1.1.8, config 0.15.27

## [0.6.38] - 2026-10-01

Summary: Fixed[3]

### Fixed

 - fix: upload attestation assets through the asset writer
 - fix: authenticate App-installation asset uploads
 - fix: keep GitHub's reason in asset upload errors

## [0.6.37] - 2026-09-30

Summary: Fixed[1]

### Fixed

 - fix: fail push_commit when the remote rejects a ref

## [0.6.36] - 2026-09-24

Summary: Dependencies[1], Fixed[2]

### Fixed

 - fix: address code-review findings on lazy client
 - fix: defer Octocrab construction past runtime

### Dependencies

 - fix(deps): update rust crate thiserror to 2.0.21

## [0.6.35] - 2026-09-23

Summary: Dependencies[9], Fixed[1]

### Fixed

 - fix(security): stop logging secrets at trace

### Dependencies

 - Updated dependencies: rstest 0.27.0, toml 1.1.6, reqwest 0.13.5, config 0.15.26, clap 4.6.7, cargo_toml 1.0.1, base62 2.2.6, uuid 1.26.1
 - chore(deps): replace octocrate with octocrab

## [0.6.34] - 2026-08-28

Summary: Added[2], Changed[1], Dependencies[6], Fixed[2]

### Added

 - feat: unauthenticated download_release_asset
 - feat: headless release-asset writer

### Fixed

 - fix: delegate upload/publish to writer
 - fix: dedupe ReleaseAssetClient/Writer new()

### Changed

 - refactor: nest bsky/linkedin CIExit variants

### Dependencies

 - Updated dependencies: owo-colors 4.4.0, uuid 1.26.0, sigstore_protobuf_specs 0.5.2, link-bridge 0.2.7, log 0.4.34

## [0.6.33] - 2026-08-19

Summary: Added[1], Fixed[1]

### Added

 - feat: add pcu-release-assets crate

### Fixed

 - fix: address PR #1052 review feedback

## [0.6.32] - 2026-08-16

Summary: Added[1], Fixed[1]

### Added

 - feat(release): add download_release_asset to Client

### Fixed

 - fix(release): gate download_release_asset on draft

## [0.6.31] - 2026-08-12

Summary: Changed[1], Dependencies[6], Fixed[1], Security[2]

### Fixed

 - fix(release): add missing binstall signing scaffold to pcu

### Changed

 - refactor: simplify feature-gate guard and settings

### Security

 - fix: dedupe crate-absence checks, add tracking issues
 - feat: gate bsky and linkedin behind features

### Dependencies

 - Updated dependencies: config 0.15.25, toml 1.1.4, thiserror 2.0.20, kdeets 0.1.32, clap 4.6.6, base64 0.23.1

## [0.6.30] - 2026-07-31

Summary: Changed[1], Dependencies[1], Fixed[3], Security[1]

### Fixed

 - fix: stage absolute paths instead of silently ignoring them
 - fix: prefer a published release over a stale draft
 - fix: support immutable releases via draft-first flow

### Changed

 - refactor: fetch release candidates in one GraphQL query

### Security

 - feat: gate the attestation surface behind a feature

### Dependencies

 - fix(deps): update rust crate base64 to 0.23.0

## [0.6.29] - 2026-07-23

Summary: Added[1], Dependencies[7], Fixed[1]

### Added

 - feat: default `pcu release` prlog commit to ci-skip

### Fixed

 - fix(release): fail on missing binary signing scaffold

### Dependencies

 - Updated dependencies: uuid 1.24.0, toml 1.1.3, tokio 1.53.1, thiserror 2.0.19, regex 1.13.1, kdeets 0.1.31, clap 4.6.4

## [0.6.28] - 2026-06-26

Summary: Added[3], Changed[1], Dependencies[3], Fixed[3]

### Added

 - feat: make pr ci-skip flag negatable too
 - feat: make release ci-skip flag negatable
 - feat: controllable ci-skip on the release prlog commit

### Fixed

 - fix: pcu owns a safe, well-named release push
 - fix: ensure_github_release never reports false success
 - fix: retry tag visibility before skipping release

### Changed

 - refactor: move test modules to end of release.rs

### Dependencies

 - Updated dependencies: cargo_toml 1, uuid 1.23.4, env_logger 0.11.11

## [0.6.27] - 2026-06-23

No notable changes.

## [0.6.26] - 2026-06-22

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: log 0.4.33, link-bridge 0.2.6

## [0.6.25] - 2026-06-18

Summary: Fixed[2]

### Fixed

 - fix: only add ci-skip marker on default-branch prlog
 - fix: pr commit uses configured message (skip-ci)

## [0.6.24] - 2026-06-18

Summary: Fixed[1]

### Fixed

 - fix: enable git2 https+ssh features (TLS)

## [0.6.23] - 2026-06-17

Summary: Added[1]

### Added

 - feat: add --skip-ci to pcu pr

## [0.6.22] - 2026-06-12

Summary: Added[3], Dependencies[7], Fixed[1]

### Added

 - feat: explicit GPG signing key on SignConfig
 - feat: idempotent upload_release_asset (delete-then-replace)
 - feat: explicit commit identity on SignConfig

### Fixed

 - fix: adapt to git2 0.21 breaking string-method changes

### Dependencies

 - Updated dependencies: regex 1.12.4, uuid 1.23.3, unicode-segmentation 1.13.3, reqwest 0.13.4, log 0.4.32, sigstore 0.14.0, serde_json 1.0.150

## [0.6.21] - 2026-05-21

Summary: Fixed[1]

### Fixed

 - fix(git_ops): stage_paths handles directory paths

## [0.6.20] - 2026-05-20

Summary: Added[2], Changed[1], Dependencies[2], Fixed[4]

### Added

 - feat: expose library APIs for GPG import, staged paths, local client, and release asset upload
 - feat(gen-linkedin): warn when PCU_LINKEDIN_API_VERSION override is stale

### Fixed

 - fix(docs): resolve intra-doc links in new_local methods
 - fix(clippy): replace sort_by with sort_by_key
 - fix(gen-linkedin): update default API version to 202604
 - fix(logging): add gen_linkedin to log filter

### Changed

 - refactor: eliminate code duplication flagged by SonarQube

### Dependencies

 - Updated dependencies: tokio 1.52.3, reqwest 0.13.3

## [0.6.19] - 2026-04-18

Summary: Dependencies[4], Fixed[2]

### Fixed

 - fix: use PCU_ prefix in error messages; document audit ignore policy
 - fix(gen-linkedin): make LinkedIn-Version header configurable; fix rustls-webpki CVEs

### Dependencies

 - Updated dependencies: tokio 1.52.1, uuid 1.23.1, sigstore_protobuf_specs 0.5.1, clap 4.6.1

## [0.6.18] - 2026-04-09

Summary: Changed[1], Fixed[1]

### Fixed

 - fix(push): rewrite SSH remote to HTTPS when App token is present

### Changed

 - refactor(push): extract make_credential to reduce cognitive complexity

## [0.6.17] - 2026-04-07

Summary: Fixed[1]

### Fixed

 - fix(release): retry get_release_by_tag on 404

## [0.6.16] - 2026-04-06

Summary: Added[8], Changed[3], Dependencies[7], Fixed[2]

### Added

 - feat(create-issue): add label support with ci-created default
 - feat: add comment-pr subcommand to post a PR comment
 - feat(cli): add create-issue subcommand
 - feat(linkedin): add draft and post subcommands
 - feat: add --from-branch flag to bsky draft
 - feat: add --push flag to bsky draft
 - feat: add pcu trigger --webhook subcommand
 - feat: use kdeets_lib for crate version check

### Fixed

 - fix: sha2 0.11 digest LowerHex removed
 - fix(linkedin): use lowercase config keys for access token and author URN

### Changed

 - refactor: extract resolve_owner/resolve_repo to remove duplication
 - refactor: move test module to bottom of cmd_draft
 - refactor: replace curl subprocess with reqwest in attest

### Dependencies

 - Updated dependencies: uuid 1.23.0, unicode-segmentation 1.13.2, tokio 1.51.0, sha2 0.11.0, toml 1.1.2, link-bridge 0.2.5, reqwest 0.13.2

## [0.6.15] - 2026-03-28

Summary: Dependencies[2], Fixed[1]

### Fixed

 - fix: make TagTarget pub to match public trait interface

### Dependencies

 - Updated dependencies: env_logger 0.11.10, toml 1.1.0

## [0.6.14] - 2026-03-19

Summary: Dependencies[4], Fixed[1]

### Fixed

 - fix: GPG-sign workspace version tags

### Dependencies

 - Updated dependencies: clap 4.6.0, tracing-subscriber 0.3.23, toml 1.0.7, base62 2.2.4

## [0.6.13] - 2026-03-12

Summary: Dependencies[1], Fixed[1]

### Fixed

 - fix(attest): skip upload when assets already exist on GitHub release

### Dependencies

 - fix(deps): update rust crate link-bridge to 0.2.4

## [0.6.12] - 2026-03-11

Summary: Dependencies[3], Fixed[1]

### Fixed

 - fix: make release_package idempotent when GitHub release exists

### Dependencies

 - Updated dependencies: tempfile 3.27.0, toml 1.0.6, openidconnect 4.0.1

## [0.6.11] - 2026-03-10

Summary: Fixed[1]

### Fixed

 - fix: pem_to_der extracts only the leaf cert from a chain

## [0.6.10] - 2026-03-09

Summary: Fixed[1]

### Fixed

 - fix: use Fulcio v1 API for SLSA attestation

## [0.6.9] - 2026-03-06

Summary: Added[1], Changed[1], Dependencies[4], Fixed[4]

### Added

 - feat: add pcu release attest command

### Fixed

 - fix: retry get_pull_request_by_commit when empty
 - fix(862): list external contributors in report
 - fix(144): skip PR link when description is empty
 - fix(813): add --allow-empty flag to bsky draft

### Changed

 - refactor: extract classify helpers to reduce complexity

### Dependencies

 - Updated dependencies: uuid 1.22.0, toml 1.0.4, sha2 0.10.9, base64 0.22.1

## [0.6.8] - 2026-03-03

Summary: Dependencies[1], Fixed[1]

### Fixed

 - fix: add app/renovate to default label authors

### Dependencies

 - fix(deps): update rust crate tokio to 1.50.0

## [0.6.7] - 2026-02-28

Summary: Added[1], Changed[1], Dependencies[1]

### Added

 - feat: add checkout subcommand

### Changed

 - refactor: address review comments on checkout subcommand

### Dependencies

 - fix(deps): update rust crate tempfile to 3.26.0

## [0.6.6] - 2026-02-23

Summary: Added[1], Dependencies[4], Fixed[1]

### Added

 - feat(cli): add release utility subcommands

### Fixed

 - fix(cli): move tests module to end of release.rs

### Dependencies

 - Updated dependencies: owo-colors 4.3.0, toml 1.0.3, clap 4.5.60, uuid 1.21.0

## [0.6.5] - 2026-02-23

Summary: Dependencies[7], Fixed[9], Security[1]

### Fixed

 - fix(verify): include subkey IDs in GPG trust map
 - fix(auth): warn when falling back to PAT
 - fix: sync pcu version to 0.6.4 (matches crates.io)
 - fix(git): use stored token for HTTPS push auth
 - fix(pr): use git config identity in push error message
 - fix(pr): include push identity in rejection error
 - fix(git): log push URL and credential type
 - fix(pr): detect push rejection via fetch-and-recheck
 - fix: detect silent push rejection via branch-ahead check

### Security

 - fix(deps): bump MSRV to 1.88 for time security fix

### Dependencies

 - Updated dependencies: toml 1, tempfile 3.25.0, reqwest 0.13.2, regex 1.12.3, env_logger 0.11.9, clap 4.5.58

## [0.6.4] - 2026-02-01

Summary: Added[1], Changed[1], Dependencies[10], Fixed[5]

### Added

 - feat: add per-crate release workflow with independent versioning

### Fixed

 - fix: use correct authors list in label_next_pr filter
 - fix: use NEW_VERSION env var in release hooks
 - fix: reset pcu version to match crates.io
 - fix: redirect error messages to stderr in release hooks
 - fix: address SonarQube shell script code smells

### Changed

 - ♻️ refactor(client): streamline pull request title update

### Dependencies

 - Updated dependencies: uuid 1.20.0, gql_client 1.1.0, clap 4.5.56, tokio 1.49.0, url 2.5.8, toml 0.9.11, thiserror 2.0.18, serde_json 1.0.149, reqwest 0.13.1

## [0.6.3] - 2026-01-06

Summary: Added[10], Changed[7], Dependencies[7], Fixed[4]

### Added

 - ✨ feat: support read-only token for forked PR verification
 - ✨ feat: update existing PR comments instead of creating duplicates
 - ✨ feat: add PR comment reporting for signature verification
 - ✅ feat: complete verify-signatures integration
 - ✅ feat: add trust_fetcher module for GitHub API integration
 - ✅ feat: add git commit extraction with signature info
 - 🚀 feat: add verify-signatures subcommand scaffolding
 - ✨ feat: add --from-merge flag to support PR log updates on main branch
 - ✨ feat(linkedin): add linkedin share subcommand to pcu
 - ✨ feat: implement commit message signoff with --no-signoff flag

### Fixed

 - 🐛 fix: use octocrate issues API instead of gh CLI for PR comments
 - 🐛 fix: import GPG keys into system keyring for git verification
 - 🐛 fix: return error on verification failure for proper exit code
 - 🐛 fix: handle commits without associated PRs gracefully in from-merge mode

### Changed

 - ♻️ refactor: reduce run_verify cognitive complexity from 19 to <15
 - ♻️ refactor: reduce code duplication in PR comment generation
 - ♻️ refactor: optimize trust_fetcher by passing mutable reference
 - ♻️ refactor: reduce cognitive complexity in verify_commit
 - ♻️ refactor: reduce cognitive complexity of run_pull_request
 - ♻️ refactor(linkedin): factor helpers and integrate --linkedin-share into release flow
 - ♻️ refactor(bsky): use config builder for settings overrides

### Dependencies

 - Updated dependencies: tempfile 3.24.0, uuid 1.19.0, toml 0.9.10, serde_json 1.0.147, reqwest 0.12.28, log 0.4.29, git2 0.20.3

## [0.6.2] - 2025-11-28

Summary: Dependencies[4]

### Dependencies

 - Updated dependencies: tokio 1.48.0, tempfile 3.23.0, rstest 0.26.1, clap 4.5.53

## [0.6.1] - 2025-10-28

Summary: Added[1], Changed[1], Dependencies[14]

### Added

 - ✨ feat(cli): support multiple authors in label command

### Changed

 - ♻️ refactor(git_ops): enhance PR filtering by authors

### Dependencies

 - Updated dependencies: regex 1.12.2, toml 0.9.8, thiserror 2.0.17, serde 1.0.228, owo-colors 4.2.3, clap 4.5.50, uuid 1.18.1, url 2.5.7, tracing-subscriber 0.3.20, log 0.4.28, base62 2.2.3

## [0.6.0] - 2025-09-19

Summary: Breaking Changes[1], Added[2], Changed[28], Dependencies[8], Fixed[7]

### Breaking Changes

 - ♻️ refactor(client)!: rename changelog to prlog

### Added

 - ✨ feat(cli): save settings to file upon successful build
 - ✨ feat(error): add new PostError variant

### Fixed

 - 🐛 fix(cli): correct configuration key for prlog setting
 - 🐛 fix(git_ops): re-enable credential callback for git operations
 - 🐛 fix(make_release): correct options variable name
 - 🐛 fix(update_from_pr): correct changelog variable usage
 - 🐛 fix(make_release): correct error handling in changelog parsing
 - 🐛 fix(cli): correct default log file setting
 - 🐛 fix(cli): correct date handling in draft command

### Changed

 - ♻️ refactor(prlog): rename changelog to prlog
 - ♻️ refactor(cli): rename update_changelog to update_prlog
 - ♻️ refactor(update_from_pr): rename changelog to prlog
 - ♻️ refactor(pr_title): rename changelog to prlog
 - ♻️ refactor(make_release): rename changelog to prlog
 - ♻️ refactor(cli): rename changelog to prlog in release process
 - ♻️ refactor(client): rename changelog to prlog
 - ♻️ refactor(cli): rename changelog function to prlog
 - ♻️ refactor(cli): remove unnecessary file write operation
 - ♻️ refactor(git_ops): improve reference handling in GitOps
 - ♻️ refactor(update_from_pr): rename changelog to prlog
 - ♻️ refactor(client): rename changelog fields to prlog
 - ♻️ refactor(cli): add trace log for initial settings
 - ♻️ refactor(tests): rename changelog files to prlog
 - ♻️ refactor(cmd_draft): streamline post writing logic
 - ♻️ refactor(ops): simplify git_ops module import
 - ♻️ refactor(git_ops): restructure import statements
 - ♻️ refactor(graphql): reorder imports for clarity
 - ♻️ refactor(graphql): reorder imports for clarity
 - ♻️ refactor(graphql): reorder imports for clarity
 - ♻️ refactor(cli): reorder imports for better organization
 - ♻️ refactor(lib): simplify import statements
 - ♻️ refactor(client): reorder imports for clarity
 - ♻️ refactor(cli): reorder imports for clarity
 - ♻️ refactor(cmd_post): streamline post and delete process
 - ♻️ refactor(error): remove unused error variants
 - ♻️ refactor(cli): update post command dependencies
 - ♻️ refactor(post): rename and restructure post module

### Dependencies

 - fix(deps): update rust crate tracing-subscriber to v0.3.20 [security]
 - Updated dependencies: toml 0.9.5, tokio 1.47.1, thiserror 2.0.16, serde_json 1.0.143, clap-verbosity-flag 3.0.4, clap 4.5.45, cargo_toml 0.22.3

## [0.5.0] - 2025-08-12

Summary: Breaking Changes[1], Added[9], Changed[11], Fixed[4]

### Breaking Changes

 - 🔧 chore(config)!: simplify test configuration file

### Added

 - ✨ feat(cli): enhance site config path handling
 - ✨ feat(cli): add www_src_root parameter to CmdDraft
 - ✨ feat(cli): support multiple paths for CmdDraft
 - ✨ feat(pcu): enable serde feature for url crate
 - ✨ feat(logging): add logging filter for gen_bsky module
 - ✨ feat(cli): add trace logging for key parameters in cmd_draft
 - ✨ feat(cli): add site_config management in bsky draft command
 - ✨ feat(error): add new error variant for front matter
 - ✨ feat(pcu): add Cargo.toml for pcu crate

### Fixed

 - 🐛 fix(cli): handle file read errors gracefully
 - 🐛 fix(cmd_draft): add await for async bluesky post writing
 - 🐛 fix(cli): correct path handling in cmd_draft
 - 🐛 fix(cli): fix borrow issues in command execution

### Changed

 - ♻️ refactor(cli): enhance draft command flexibility
 - ♻️ refactor(cli): update site configuration initialization
 - ♻️ refactor(poster): simplify error handling in post creation
 - ♻️ refactor(site_config): use Url type for base_url
 - ♻️ refactor(error): remove unused FrontMatterError variant
 - ♻️ refactor(cli): update method for path handling in draft command
 - ♻️ refactor(cli): enhance draft processing and configuration
 - ♻️ refactor(error): update error enum definitions
 - ♻️ refactor(draft): simplify bluesky record writing process
 - ♻️ refactor(draft): improve post processing logic
 - ♻️ refactor(draft): update front matter module import

## [0.4.50] - 2025-07-28

Summary: Dependencies[7]

### Dependencies

 - Updated dependencies: uuid 1.17.0, toml 0.9.2, tokio 1.46.1, tempfile 3.20.0, serde_json 1.0.141, config 0.15.13, clap 4.5.41

## [0.4.45] - 2025-06-28

Summary: Dependencies[8]

### Dependencies

 - Updated dependencies: url 2.5.4, toml 0.8.23, owo-colors 4.2.2, gql_client 1.0.8, git2 0.20.2, color-eyre 0.6.5, clap-verbosity-flag 3.0.3, clap 4.5.40

## [0.4.43] - 2025-05-06

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate toml to 0.8.22

## [0.4.41] - 2025-04-26

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate clap to 4.5.37

## [0.4.40] - 2025-04-22

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: tokio 1.44.2, clap 4.5.36

## [0.4.38] - 2025-04-05

Summary: Dependencies[4]

### Dependencies

 - Updated dependencies: env_logger 0.11.8, clap 4.5.35, log 0.4.27

## [0.4.37] - 2025-03-29

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate clap to 4.5.34

## [0.4.36] - 2025-03-22

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: tempfile 3.19.1, git2 0.20.1

## [0.4.35] - 2025-03-15

Summary: Dependencies[7]

### Dependencies

 - Updated dependencies: uuid 1.16.0, tokio 1.44.1, cargo_toml 0.22.1, serde 1.0.219, config 0.15.11, clap 4.5.32, env_logger 0.11.7

## [0.4.34] - 2025-03-08

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: rstest 0.25.0, thiserror 2.0.12, config 0.15.9

## [0.4.33] - 2025-03-01

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: uuid 1.15.1, owo-colors 4.2.0, clap 4.5.31

## [0.4.30] - 2025-02-22

Summary: Dependencies[4]

### Dependencies

 - Updated dependencies: uuid 1.14.0, log 0.4.26, serde 1.0.218, clap 4.5.30

## [0.4.29] - 2025-02-15

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: config 0.15.8, clap 4.5.29

## [0.4.28] - 2025-02-08

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: uuid 1.13.1, clap 4.5.28

## [0.4.27] - 2025-02-01

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: uuid 1.12.1, config 0.15.7

## [0.4.26] - 2025-01-25

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: tokio 1.43.0, git2 0.20.0, clap 4.5.27

## [0.4.25] - 2025-01-18

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: thiserror 2.0.11, log 0.4.25, config 0.15.6

## [0.4.24] - 2025-01-11

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate clap to 4.5.26

## [0.4.23] - 2025-01-04

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: rstest 0.24.0, tokio 1.42.0, serde 1.0.217

## [0.4.22] - 2024-12-28

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: thiserror 2.0.9, env_logger 0.11.6, config 0.15.4

## [0.4.21] - 2024-12-21

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: config 0.15.3, thiserror 2.0.8, clap-verbosity-flag 3.0.2

## [0.4.20] - 2024-12-14

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: thiserror 2.0.6, serde 1.0.216

## [0.4.19] - 2024-12-07

Summary: Dependencies[4]

### Dependencies

 - Updated dependencies: cargo_toml 0.21.0, tracing-subscriber 0.3.19, thiserror 2.0.4, clap 4.5.23

## [0.4.18] - 2024-11-30

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: tracing 0.1.41, clap-verbosity-flag 3.0.1

## [0.4.17] - 2024-11-23

Summary: Dependencies[2]

### Dependencies

 - fix(deps): update rust crate clap-verbosity-flag to v3

## [0.4.16] - 2024-11-16

Summary: Dependencies[4]

### Dependencies

 - Updated dependencies: clap 4.5.21, thiserror 2.0.3, serde 1.0.215

## [0.4.15] - 2024-11-09

Summary: Dependencies[7]

### Dependencies

 - Updated dependencies: thiserror 2.0.1, tokio 1.41.1, url 2.5.3

## [0.4.14] - 2024-11-02

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate serde to 1.0.214

## [0.4.13] - 2024-10-26

Summary: Dependencies[6]

### Dependencies

 - Updated dependencies: regex 1.11.1, config 0.14.1, thiserror 1.0.65, serde 1.0.213, tokio 1.41.0

## [0.4.12] - 2024-10-19

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate uuid to 1.11.0

## [0.4.11] - 2024-10-12

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate clap to 4.5.20

## [0.4.10] - 2024-10-05

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: clap 4.5.19, regex 1.11.0, rstest 0.23.0

## [0.4.9] - 2024-09-28

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate clap-verbosity-flag to 2.2.2

## [0.4.8] - 2024-09-24

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: clap 4.5.18, thiserror 1.0.64

## [0.4.6] - 2024-09-14

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: tokio 1.40.0, serde 1.0.210, clap 4.5.17

## [0.2.0] - 2024-08-15

Summary: Dependencies[4]

### Dependencies

 - Updated dependencies: regex 1.10.6, env_logger 0.11.5, clap-verbosity-flag 2.2.1, clap 4.5.15

## [0.1.26] - 2024-08-10

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate rstest to 0.22.0

## [0.1.25] - 2024-08-03

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate octocrab to 0.39.0

## [0.1.12] - 2024-07-24

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate tokio to 1.39.0

## [0.1.11] - 2024-07-22

Summary: Dependencies[3]

### Dependencies

 - Updated dependencies: tokio 1.38.1, thiserror 1.0.63, clap 4.5.9

## [0.1.10] - 2024-07-13

Summary: Dependencies[8]

### Dependencies

 - Updated dependencies: keep-a-changelog 0.1.4, uuid 1.10.0, url 2.5.2, regex 1.10.5, tokio 1.38.0, clap 4.5.8, log 0.4.22

## [0.1.9] - 2024-07-06

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: clap 4.5.8, log 0.4.22

## [0.1.6] - 2024-06-19

Summary: Dependencies[1]

### Dependencies

 - fix(deps): update rust crate url to v2.5.2

## [0.1.3] - 2024-06-15

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: rstest 0.21.0, git2 0.19.0

[0.7.1]: https://github.com/jerus-org/pcu/compare/pcu-v0.7.0...pcu-v0.7.1
[0.7.0]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.42...pcu-v0.7.0
[0.6.42]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.41...pcu-v0.6.42
[0.6.41]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.40...pcu-v0.6.41
[0.6.40]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.39...pcu-v0.6.40
[0.6.39]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.38...pcu-v0.6.39
[0.6.38]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.37...pcu-v0.6.38
[0.6.37]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.36...pcu-v0.6.37
[0.6.36]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.35...pcu-v0.6.36
[0.6.35]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.34...pcu-v0.6.35
[0.6.34]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.33...pcu-v0.6.34
[0.6.33]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.32...pcu-v0.6.33
[0.6.32]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.31...pcu-v0.6.32
[0.6.31]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.30...pcu-v0.6.31
[0.6.30]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.29...pcu-v0.6.30
[0.6.29]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.28...pcu-v0.6.29
[0.6.28]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.27...pcu-v0.6.28
[0.6.27]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.26...pcu-v0.6.27
[0.6.26]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.25...pcu-v0.6.26
[0.6.25]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.24...pcu-v0.6.25
[0.6.24]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.23...pcu-v0.6.24
[0.6.23]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.22...pcu-v0.6.23
[0.6.22]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.21...pcu-v0.6.22
[0.6.21]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.20...pcu-v0.6.21
[0.6.20]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.19...pcu-v0.6.20
[0.6.19]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.18...pcu-v0.6.19
[0.6.18]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.17...pcu-v0.6.18
[0.6.17]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.16...pcu-v0.6.17
[0.6.16]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.15...pcu-v0.6.16
[0.6.15]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.14...pcu-v0.6.15
[0.6.14]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.13...pcu-v0.6.14
[0.6.13]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.12...pcu-v0.6.13
[0.6.12]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.11...pcu-v0.6.12
[0.6.11]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.10...pcu-v0.6.11
[0.6.10]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.9...pcu-v0.6.10
[0.6.9]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.8...pcu-v0.6.9
[0.6.8]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.7...pcu-v0.6.8
[0.6.7]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.6...pcu-v0.6.7
[0.6.6]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.5...pcu-v0.6.6
[0.6.5]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.4...pcu-v0.6.5
[0.6.4]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.3...pcu-v0.6.4
[0.6.3]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.2...pcu-v0.6.3
[0.6.2]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.1...pcu-v0.6.2
[0.6.1]: https://github.com/jerus-org/pcu/compare/pcu-v0.6.0...pcu-v0.6.1
[0.6.0]: https://github.com/jerus-org/pcu/compare/v0.5.0...pcu-v0.6.0
[0.5.0]: https://github.com/jerus-org/pcu/compare/v0.4.56...v0.5.0
[0.4.50]: https://github.com/jerus-org/pcu/compare/v0.4.49...v0.4.50
[0.4.45]: https://github.com/jerus-org/pcu/compare/v0.4.44...v0.4.45
[0.4.43]: https://github.com/jerus-org/pcu/compare/v0.4.42...v0.4.43
[0.4.41]: https://github.com/jerus-org/pcu/compare/v0.4.40...v0.4.41
[0.4.40]: https://github.com/jerus-org/pcu/compare/v0.4.39...v0.4.40
[0.4.38]: https://github.com/jerus-org/pcu/compare/v0.4.37...v0.4.38
[0.4.37]: https://github.com/jerus-org/pcu/compare/v0.4.36...v0.4.37
[0.4.36]: https://github.com/jerus-org/pcu/compare/v0.4.35...v0.4.36
[0.4.35]: https://github.com/jerus-org/pcu/compare/v0.4.34...v0.4.35
[0.4.34]: https://github.com/jerus-org/pcu/compare/v0.4.33...v0.4.34
[0.4.33]: https://github.com/jerus-org/pcu/compare/v0.4.32...v0.4.33
[0.4.30]: https://github.com/jerus-org/pcu/compare/v0.4.29...v0.4.30
[0.4.29]: https://github.com/jerus-org/pcu/compare/v0.4.28...v0.4.29
[0.4.28]: https://github.com/jerus-org/pcu/compare/v0.4.27...v0.4.28
[0.4.27]: https://github.com/jerus-org/pcu/compare/v0.4.26...v0.4.27
[0.4.26]: https://github.com/jerus-org/pcu/compare/v0.4.25...v0.4.26
[0.4.25]: https://github.com/jerus-org/pcu/compare/v0.4.24...v0.4.25
[0.4.24]: https://github.com/jerus-org/pcu/compare/v0.4.23...v0.4.24
[0.4.23]: https://github.com/jerus-org/pcu/compare/v0.4.22...v0.4.23
[0.4.22]: https://github.com/jerus-org/pcu/compare/v0.4.21...v0.4.22
[0.4.21]: https://github.com/jerus-org/pcu/compare/v0.4.20...v0.4.21
[0.4.20]: https://github.com/jerus-org/pcu/compare/v0.4.19...v0.4.20
[0.4.19]: https://github.com/jerus-org/pcu/compare/v0.4.18...v0.4.19
[0.4.18]: https://github.com/jerus-org/pcu/compare/v0.4.17...v0.4.18
[0.4.17]: https://github.com/jerus-org/pcu/compare/v0.4.16...v0.4.17
[0.4.16]: https://github.com/jerus-org/pcu/compare/v0.4.15...v0.4.16
[0.4.15]: https://github.com/jerus-org/pcu/compare/v0.4.14...v0.4.15
[0.4.14]: https://github.com/jerus-org/pcu/compare/v0.4.13...v0.4.14
[0.4.13]: https://github.com/jerus-org/pcu/compare/v0.4.12...v0.4.13
[0.4.12]: https://github.com/jerus-org/pcu/compare/v0.4.11...v0.4.12
[0.4.11]: https://github.com/jerus-org/pcu/compare/v0.4.10...v0.4.11
[0.4.10]: https://github.com/jerus-org/pcu/compare/v0.4.9...v0.4.10
[0.4.9]: https://github.com/jerus-org/pcu/compare/v0.4.8...v0.4.9
[0.4.8]: https://github.com/jerus-org/pcu/compare/v0.4.7...v0.4.8
[0.4.6]: https://github.com/jerus-org/pcu/compare/v0.4.5...v0.4.6
[0.2.0]: https://github.com/jerus-org/pcu/compare/v0.1.26...v0.2.0
[0.1.26]: https://github.com/jerus-org/pcu/compare/v0.1.25...v0.1.26
[0.1.25]: https://github.com/jerus-org/pcu/compare/v0.1.24...v0.1.25
[0.1.12]: https://github.com/jerus-org/pcu/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/jerus-org/pcu/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/jerus-org/pcu/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/jerus-org/pcu/compare/v0.1.8...v0.1.9
[0.1.6]: https://github.com/jerus-org/pcu/compare/v0.1.5...v0.1.6
[0.1.3]: https://github.com/jerus-org/pcu/compare/v0.1.2...v0.1.3

