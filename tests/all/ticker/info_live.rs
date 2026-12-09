use crate::common::{assert_fields_parse, live_or_record_enabled};
use yfinance_rs::{Ticker, YfClient};

/// Shape check for the combined quoteSummary request behind `info()`, which
/// asks for eight modules at once.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_info_smoke_and_or_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let info = Ticker::new(&client, "MSFT")
        .info_with_diagnostics()
        .await
        .unwrap();

    assert_fields_parse("info", &info.diagnostics);
    let info = info.data;
    assert_eq!(info.snapshot.instrument.symbol.as_str(), "MSFT");
    assert!(info.snapshot.last.is_some(), "quote price");
    assert!(info.key_statistics.market_cap.is_some(), "summaryDetail");
    assert!(info.profile.is_some(), "assetProfile");
    assert!(info.calendar.is_some(), "calendarEvents");
    assert!(info.price_target.is_some(), "financialData");
    assert!(info.recommendation_summary.is_some(), "recommendationTrend");
}
