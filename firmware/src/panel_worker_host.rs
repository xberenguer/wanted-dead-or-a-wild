//! Host-only entrypoint for the actual worker and pure diagnostic helper.
//! rustc --test firmware/src/panel_worker_host.rs; no HAL or copied logic.
#[allow(dead_code)]
mod panel_worker;
#[allow(dead_code)]
mod runtime_metrics;
