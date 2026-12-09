# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Use `#![pyo3(legacy_from_py_object)]` at the start of a `define_tags_python!` invocation to generate string and enum tags for PyO3 before 0.28.

## [0.0.7](https://github.com/chalk-ai/chalk-metrics/compare/v0.0.6...v0.0.7) - 2026-12-09

### Added

- record histogram observations in batches
- optionally retain idle series across flushes
- record string tags without allocating through borrowed <Metric>Ref structs

### Fixed

- keep tag sets that share a hash as separate series
- compare tag keys as well as values; correct collision and error-bound docs
- detect tag-hash collisions on series lookup
- saturate the idle-flush counter
- compare tag keys as well as values; correct collision and error-bound docs
- detect tag-hash collisions on series lookup
- limit worker errors per exporter, report them at shutdown, restart the raw interval after an early drain
- send StatsD datagrams while formatting, count drops, drain raw samples sooner

### Other

- Restack idle retention and preserve flush semantics for gauges and batches
- Restack borrowed tag recording on the updated lookup and batch APIs
- Merge main into the sketch and series lookup changes
- *(deps)* update serde_json to 1.0.157
- create series in one out-of-line function; generated code keeps only the hit path
- record through the plain entry match again; one non-generic function for colliding tag sets
- keep the probing loop out of generated code; compare tags by pointer first
- a new series is not compared and a hit is compared once
- use the std hasher for tag hashes again
- keep each metric's expansion small to restore macro compile time
- estimate StatsD percentiles in one sketch walk
- hash tag values with foldhash
- faster sketch walks with identical output
- write the touched flag only when retention is on and it is not already set
- exercise idle eviction under concurrency; leave the gauge path untouched
- drop dead tag-trait methods; describe the single hash path
- drop Debug from borrowed metric structs and the owned tags_match shim
- keep each metric's expansion small to restore macro compile time
- estimate StatsD percentiles in one sketch walk
- hash tag values with foldhash
- faster sketch walks with identical output
- Merge branch 'main' into claude/benchmark-goals-report-a57568
- Add goalpost benchmarks and an allocation-budget test

## [0.0.6](https://github.com/chalk-ai/chalk-metrics/compare/v0.0.5...v0.0.6) - 2026-11-17

### Fixed

- compare actual tags when series hashes collide
- stop replaying idle gauge values after flush

### Other

- Merge pull request #22 from chalk-ai/je/cha-12486-expire-gauges
- reproduce colliding tag hashes merging metric series
- reproduce stale gauge emission and retention (CHA-12486)

## [0.0.5](https://github.com/chalk-ai/chalk-metrics/compare/v0.0.4...v0.0.5) - 2026-11-17

### Fixed

- deliver StatsD output in smaller bursts and count what is dropped ([#17](https://github.com/chalk-ai/chalk-metrics/pull/17))

### Other

- add goalpost benchmarks and an allocation-budget test ([#14](https://github.com/chalk-ai/chalk-metrics/pull/14))

## [0.0.4](https://github.com/chalk-ai/chalk-metrics/compare/v0.0.0...v0.0.4) - 2026-11-14

### Security

- Fix RUSTSEC-2026-0386 (tokio) and, with `python-bindings`, RUSTSEC-2026-0176/0177 (pyo3).

### Added

- IPv6 StatsD destinations.
- Bounded raw-sample queue and a separate raw flush interval.

### Changed

- Distribution exporters receive every observation instead of a sketch mean;
  values are packed by default (Datadog Agent 6.25+/7.25+).
- Explicit StatsD histogram modes override the deprecated `aggregate_distr_metrics` toggle.
- Exporting sketches as Distribution returns an error; use `export_raw_points`.
- `python-bindings` requires pyo3 0.30. MSRV is 1.88. tokio's `net` feature is no
  longer enabled.
- `chalk-metrics-macros` is now published alongside `chalk-metrics`.

### Fixed

- Series lookup after aggregation-map growth no longer splits or drops data.
- UDS connections survive backpressure and reconnect after failures.
