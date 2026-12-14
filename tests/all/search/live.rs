use crate::common::{assert_fields_parse, live_or_record_enabled};
use yfinance_rs::{SearchBuilder, YfClient};

/// Shape check for the search endpoint. With `YF_RECORD=1` it records
/// `search_v1_apple.json`, which the offline search tests read.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_search_smoke_and_or_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let resp = SearchBuilder::new(&client, "apple")
        .fetch_with_diagnostics()
        .await
        .unwrap();

    assert_fields_parse("search", &resp.diagnostics);
    let aapl = resp
        .data
        .results
        .iter()
        .find(|q| q.instrument.symbol.as_str() == "AAPL")
        .expect("AAPL among search results for 'apple'");
    assert!(aapl.name.is_some(), "AAPL shortname");
    assert!(aapl.instrument.exchange.is_some(), "AAPL exchange");
}
