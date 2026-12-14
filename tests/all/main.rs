// All integration tests build into this one binary so Cargo links and runs
// one test executable instead of one per suite. Select a suite with its
// module path as the filter, e.g. `cargo test --test all -- analysis::`.

mod common;

mod analysis;
mod auth;
mod core;
mod currency;
mod download;
mod esg;
mod fundamentals;
mod history;
mod holders;
mod news;
mod profile;
mod quotes;
mod quotes_status_mapping;
mod screener;
mod search;
#[cfg(feature = "stream")]
mod stream;
mod ticker;
