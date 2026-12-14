use crate::common::live_or_record_enabled;
use yfinance_rs::{Ticker, YfClient};

/// Shape check for the Business Insider ISIN search. With `YF_RECORD=1` it
/// records `isin_search_AAPL.json`, which the offline ISIN tests read.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_isin_smoke_and_or_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let isin = Ticker::new(&client, "AAPL").isin().await.unwrap();

    assert_eq!(isin.as_deref(), Some("US0378331005"));
}
