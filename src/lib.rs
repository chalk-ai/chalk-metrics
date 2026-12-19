//! # chalk-metrics
//!
//! Efficient metrics aggregation with Rust macro definitions and pluggable
//! exporters.
//!
//! ## Overview
//!
//! Define your metrics with Rust macros, then record metrics with
//! low overhead and cached tag data. Each
//! metric is a struct with a `.record()` method that enforces the correct
//! value type at compile time. Histograms also accept arrays, slices, and vectors
//! of observations via `.batch_record(values)`, hashing the shared tags once per batch.
//! Gauges export the latest value recorded since the previous flush and stop
//! exporting when recording stops.
//!
//! ## Quick Start
//!
//! **1. Define tags, namespaces, and metrics in Rust:**
//!
//! ```rust,ignore
//! chalk_metrics::define_tags! {
//!     pub Status => "status" {
//!         Success => "success",
//!         Failure => "failure",
//!     },
//!     pub Endpoint => "endpoint";
//! }
//!
//! chalk_metrics::define_namespaces! {
//!     pub Http => "http";
//! }
//!
//! chalk_metrics::define_metrics! {
//!     group(namespace = Http, tags = [Endpoint, Status]) {
//!         pub count HttpRequestCount => "request_count", "Total requests";
//!     }
//! }
//! ```
//!
//! **2. Initialize and record:**
//!
//! ```rust,ignore
//! use chalk_metrics::export::prometheus::PrometheusExporter;
//!
//! fn main() {
//!     chalk_metrics::client::builder()
//!         .with_exporter(PrometheusExporter::builder().build())
//!         .flush_interval(std::time::Duration::from_secs(10))
//!         .init();
//!
//!     HttpRequestCount {
//!         endpoint: Endpoint::from("/api"),
//!         status: Status::Success,
//!     }.record();  // count: no arg = increment by 1
//!
//!     // Borrowed form: string tags are `&str`, so recording allocates nothing.
//!     HttpRequestCountRef {
//!         endpoint: "/api",
//!         status: Status::Success,
//!     }.record();
//! }
//! ```
//!
//! Every metric with tags has an owned struct (`HttpRequestCount`, string tags
//! are `Endpoint(String)`) and a borrowed `<Metric>Ref<'a>` struct
//! (`HttpRequestCountRef`, string tags are `&str`). Both record the same
//! series; `metric.borrowed()` converts the owned form. Prefer the `Ref` form
//! when you only hold a `&str`.

extern crate self as chalk_metrics;

pub use chalk_metrics_macros::define_namespaces;
pub use chalk_metrics_macros::{define_metric_py_bindings, define_tag_py_bindings};
#[cfg(feature = "python-bindings")]
pub use chalk_metrics_macros::{
    define_metrics_python as define_metrics, define_tags_python as define_tags,
};

#[cfg(not(feature = "python-bindings"))]
pub use chalk_metrics_macros::{define_metrics, define_tags};

#[doc(hidden)]
#[path = "private.rs"]
pub mod __private;
pub(crate) mod aggregator;
pub mod client;
pub mod export;
pub mod generated;
mod macros;
mod worker;
