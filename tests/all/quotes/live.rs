use crate::common::{assert_fields_parse, live_or_record_enabled};
use yfinance_rs::{QuotesBuilder, YfClient};

/// Shape check for a batch quote v7 request. With `YF_RECORD=1` it records
/// `quote_v7_AAPL-MSFT.json`, which `offline_multi_quotes_uses_recorded_fixture`
/// reads. Run it alone with `just test-record quotes record_multi_quotes_live`.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn record_multi_quotes_live() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let response = QuotesBuilder::new(&client)
        .symbols(["AAPL", "MSFT"])
        .fetch_with_diagnostics()
        .await
        .unwrap();

    assert_fields_parse("batch quote v7", &response.diagnostics);
    let mut symbols: Vec<_> = response
        .data
        .iter()
        .map(|q| q.instrument.symbol.as_str())
        .collect();
    symbols.sort_unstable();
    assert_eq!(symbols, ["AAPL", "MSFT"]);
}
