mod actions;
mod capital_gains;
mod data_quality;
mod fast_info;
mod history_convenience;
mod info_live;
mod info_offline;
mod isin_live;
mod isin_offline;
mod key_statistics;
mod live;
mod offline;
mod options;
mod options_expiry_from_url_fallback;
// Named so the `profile::` suite filter doesn't also select these tests.
#[path = "profile.rs"]
mod profile_via_ticker;
mod quote;
mod shares;
