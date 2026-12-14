use crate::common::{assert_fields_parse, live_or_record_enabled};
use yfinance_rs::{Ticker, YfClient};

/// Shape check for the `financialData` price-target fields.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_price_target_smoke() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let target = Ticker::new(&client, "MSFT")
        .analyst_price_target_with_diagnostics(None)
        .await
        .unwrap();

    assert_fields_parse("financialData price target", &target.diagnostics);
    let pt = target.data;
    assert!(pt.mean.is_some(), "targetMeanPrice");
    assert!(pt.high.is_some(), "targetHighPrice");
    assert!(pt.low.is_some(), "targetLowPrice");
    assert!(pt.number_of_analysts.is_some(), "numberOfAnalystOpinions");
}
