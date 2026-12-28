# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0](https://github.com/secana/provcfg/compare/provcfg-v0.2.1...provcfg-v0.3.0) - 2026-12-28

### Fixed

- [**breaking**] do not show a value that is set in place of a section

### Other

- *(deps)* bump thiserror from 2.0.21 to 2.0.24 ([#65](https://github.com/secana/provcfg/pull/65))
- *(deps)* bump tokio from 1.54.2 to 1.55.0
- *(deps)* bump thiserror from 2.0.21 to 2.0.24

## [0.2.1](https://github.com/secana/provcfg/compare/provcfg-v0.2.0...provcfg-v0.2.1) - 2026-12-28

### Added

- add Secret, a string masked in logs and output
- *(sources)* name the key or variable of an invalid value
- reject unknown settings with Config::deny_unknown_keys

### Fixed

- *(sources)* keep the errors of text values and document what they show
- *(sources)* keep text out of type errors and name a failed section
- *(env)* do not panic on variables that are not UTF-8

### Other

- describe strict keys and Secret in the README
- *(deps)* bump tokio from 1.54.1 to 1.54.2 ([#60](https://github.com/secana/provcfg/pull/60))
- *(deps)* bump erased-serde from 0.4.11 to 0.4.12 ([#61](https://github.com/secana/provcfg/pull/61))
- *(deps)* bump trybuild from 1.0.127 to 1.0.128
- *(deps)* bump erased-serde from 0.4.11 to 0.4.12
- *(deps)* bump tokio from 1.54.1 to 1.54.2
- *(deps)* bump serde from 1.0.229 to 1.0.230 ([#59](https://github.com/secana/provcfg/pull/59))
- *(deps)* bump trybuild from 1.0.126 to 1.0.127 ([#57](https://github.com/secana/provcfg/pull/57))
- *(deps)* bump serde from 1.0.229 to 1.0.230
- *(deps)* bump serde_json from 1.0.154 to 1.0.157
- *(deps)* bump trybuild from 1.0.126 to 1.0.127
- *(deps)* bump trybuild from 1.0.125 to 1.0.126
- *(deps)* bump clap from 4.6.9 to 4.6.10 ([#54](https://github.com/secana/provcfg/pull/54))
- *(deps)* bump toml from 1.2.1+spec-1.1.0 to 1.2.3+spec-1.1.0
- *(deps)* bump clap from 4.6.9 to 4.6.10
- *(deps)* bump clap from 4.6.7 to 4.6.9 ([#53](https://github.com/secana/provcfg/pull/53))
- *(deps)* bump clap from 4.6.7 to 4.6.9
- *(deps)* bump trybuild from 1.0.122 to 1.0.125
- *(deps)* bump cachix/install-nix-action from 31 to 32
- *(deps)* bump syn from 3.0.9 to 3.0.10 ([#48](https://github.com/secana/provcfg/pull/48))
- *(deps)* bump toml from 1.2.0+spec-1.1.0 to 1.2.1+spec-1.1.0 ([#50](https://github.com/secana/provcfg/pull/50))
- *(deps)* bump toml from 1.2.0+spec-1.1.0 to 1.2.1+spec-1.1.0
- *(deps)* bump arc-swap from 1.9.3 to 1.9.5
- *(deps)* bump syn from 3.0.9 to 3.0.10
- *(deps)* bump toml from 1.1.8+spec-1.1.0 to 1.2.0+spec-1.1.0
- *(deps)* bump erased-serde from 0.4.10 to 0.4.11

## [0.2.0](https://github.com/secana/provcfg/compare/provcfg-v0.1.2...provcfg-v0.2.0) - 2026-11-01

### Added

- *(sea-orm)* [**breaking**] JSON values, validator, writable keys and batch writes
- *(live)* [**breaking**] validator and preview for LiveConfig
- *(sources)* parse JSON for lists, maps and structs with with_json_values
- *(sea-orm)* add LiveSettings with validated write-back
- *(live)* add LiveConfig and DynamicSource for runtime reloads
- *(env)* [**breaking**] read environment variables when the source is created
- *(sea-orm)* add provcfg-sea-orm crate for SQLite and PostgreSQL sources
- *(sources)* add KeyValueSource for flat dotted-key entries
- add Category::Database for database-backed sources

### Other

- *(sea-orm)* add a live_settings example service
- *(sea-orm)* document LiveSettings, write-back and watching
- describe live reloading in the README
- describe database sources in the README
- run PostgreSQL integration tests against a service container
- *(sources)* extract string tree deserializer from env source

## [0.1.2](https://github.com/secana/provcfg/compare/provcfg-v0.1.1...provcfg-v0.1.2) - 2026-10-30

### Fixed

- keep env values as strings and convert them to the field type

### Other

- release v0.1.1 ([#40](https://github.com/secana/provcfg/pull/40))

## [0.1.1](https://github.com/secana/provcfg/compare/provcfg-v0.1.0...provcfg-v0.1.1) - 2026-10-30

### Other

- update flake.nix
- Merge pull request #39 from secana/dependabot/cargo/main/syn-3.0.9
- *(deps)* bump syn from 3.0.7 to 3.0.9
- *(deps)* bump serde_json from 1.0.152 to 1.0.154
- Merge pull request #36 from secana/dependabot/cargo/main/syn-3.0.7
- Merge pull request #37 from secana/dependabot/cargo/main/serde_json-1.0.152
- Merge pull request #35 from secana/dependabot/cargo/main/toml-1.1.8spec-1.1.0
- *(deps)* bump serde_json from 1.0.151 to 1.0.152
- *(deps)* bump syn from 3.0.6 to 3.0.7
- *(deps)* bump toml from 1.1.6+spec-1.1.0 to 1.1.8+spec-1.1.0
- *(deps)* bump trybuild from 1.0.121 to 1.0.122
- *(deps)* bump thiserror from 2.0.20 to 2.0.21
- Merge pull request #31 from secana/dependabot/cargo/main/clap-4.6.7
- *(deps)* bump syn from 3.0.5 to 3.0.6
- *(deps)* bump clap from 4.6.6 to 4.6.7
- Merge pull request #30 from secana/dependabot/cargo/main/syn-3.0.5
- Merge pull request #29 from secana/dependabot/cargo/main/toml-1.1.6spec-1.1.0
- *(deps)* bump syn from 3.0.4 to 3.0.5
- *(deps)* bump toml from 1.1.5+spec-1.1.0 to 1.1.6+spec-1.1.0
- *(deps)* bump trybuild from 1.0.120 to 1.0.121
- *(deps)* bump toml from 1.1.4+spec-1.1.0 to 1.1.5+spec-1.1.0
- *(deps)* bump syn from 3.0.3 to 3.0.4
- *(deps)* bump thiserror from 2.0.19 to 2.0.20
- Merge pull request #24 from secana/dependabot/cargo/main/clap-4.6.6
- *(deps)* bump clap from 4.6.5 to 4.6.6
- *(deps)* bump trybuild from 1.0.118 to 1.0.120
- Merge pull request #22 from secana/dependabot/cargo/main/toml-1.1.4spec-1.1.0
- *(deps)* bump toml from 1.1.3+spec-1.1.0 to 1.1.4+spec-1.1.0
- *(deps)* bump clap from 4.6.4 to 4.6.5
- Merge pull request #19 from secana/dependabot/cargo/main/syn-3.0.3
- Merge pull request #18 from secana/dependabot/cargo/main/quote-1.0.47
- Merge pull request #17 from secana/dependabot/cargo/main/clap-4.6.4
- Merge pull request #16 from secana/dependabot/cargo/main/serde-1.0.229
- *(deps)* bump syn from 3.0.2 to 3.0.3
- *(deps)* bump quote from 1.0.46 to 1.0.47
- *(deps)* bump clap from 4.6.3 to 4.6.4
- *(deps)* bump serde from 1.0.228 to 1.0.229
- *(deps)* bump serde_json from 1.0.150 to 1.0.151
- *(deps)* bump thiserror from 2.0.18 to 2.0.19
- Merge pull request #13 from secana/dependabot/cargo/main/toml-1.1.3spec-1.1.0
- Merge pull request #14 from secana/dependabot/cargo/main/proc-macro2-1.0.107
- Merge pull request #12 from secana/dependabot/cargo/main/clap-4.6.3
- *(deps)* bump proc-macro2 from 1.0.106 to 1.0.107
- *(deps)* bump toml from 1.1.2+spec-1.1.0 to 1.1.3+spec-1.1.0
- *(deps)* bump clap from 4.6.1 to 4.6.3
- *(deps)* bump syn from 2.0.118 to 3.0.2
- *(deps)* bump trybuild from 1.0.117 to 1.0.118
- Merge pull request #8 from secana/dependabot/cargo/main/trybuild-1.0.117
- Merge pull request #6 from secana/dependabot/cargo/main/syn-2.0.118
- *(deps)* bump trybuild from 1.0.116 to 1.0.117
- *(deps)* bump quote from 1.0.45 to 1.0.46
- *(deps)* bump syn from 2.0.117 to 2.0.118
- *(deps)* bump actions/checkout from 6 to 7
- Merge pull request #4 from secana/dependabot/cargo/main/toml-1.1.2spec-1.1.0
- *(deps)* bump toml from 0.9.12+spec-1.1.0 to 1.1.2+spec-1.1.0
- *(deps)* bump serde_json from 1.0.149 to 1.0.150

## [0.1.0](https://github.com/secana/provcfg/releases/tag/provcfg-v0.1.0) - 2026-05-25

### Added

- config crate that keeps track of the ogirin of values

### Other

- Initial commit
