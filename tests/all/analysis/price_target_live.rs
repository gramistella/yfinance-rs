use crate::common::live_or_record_enabled;
use yfinance_rs::{Ticker, YfClient};

/// Shape check for the `financialData` price-target fields.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_price_target_smoke() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let pt = Ticker::new(&client, "MSFT")
        .analyst_price_target(None)
        .await
        .unwrap();

    assert!(pt.mean.is_some(), "targetMeanPrice");
    assert!(pt.high.is_some(), "targetHighPrice");
    assert!(pt.low.is_some(), "targetLowPrice");
    assert!(pt.number_of_analysts.is_some(), "numberOfAnalystOpinions");
}
