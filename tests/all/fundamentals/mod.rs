#[path = "cached_rows.rs"]
mod fundamentals_cached_rows;
#[path = "caching_synthetic.rs"]
mod fundamentals_caching_synth;
#[path = "live.rs"]
mod fundamentals_live;
#[path = "new_fields.rs"]
mod fundamentals_new_fields;
#[path = "offline.rs"]
mod fundamentals_offline;
#[path = "retry_synthetic.rs"]
mod fundamentals_retry_synth;
// Named so the `currency::` suite filter doesn't also select these tests.
#[path = "statement_currency.rs"]
mod fundamentals_statement_currency_codes;
#[path = "status_synthetic.rs"]
mod fundamentals_status_synth;
