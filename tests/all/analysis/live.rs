use crate::common::live_or_record_enabled;
use yfinance_rs::{Ticker, YfClient};

/// Shape check for the analysis quoteSummary modules. With `YF_RECORD=1` it
/// records the `analysis_api_*` fixtures the offline analysis tests read.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_analysis_smoke_and_or_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let aapl = Ticker::new(&client, "AAPL");

    let trend = aapl.recommendations().await.unwrap();
    let latest = trend.first().expect("AAPL recommendation trend rows");
    assert!(latest.buy.is_some() && latest.hold.is_some() && latest.sell.is_some());

    let summary = Ticker::new(&client, "MSFT")
        .recommendations_summary()
        .await
        .unwrap();
    assert!(summary.latest_period.is_some());
    assert!(summary.mean.is_some(), "financialData.recommendationMean");

    let upgrades = Ticker::new(&client, "GOOGL")
        .upgrades_downgrades()
        .await
        .unwrap();
    let latest = upgrades.first().expect("GOOGL upgrade/downgrade rows");
    assert!(latest.firm.is_some() && latest.to_grade.is_some() && latest.action.is_some());

    let earnings_trend = aapl.earnings_trend(None).await.unwrap();
    assert!(
        earnings_trend.iter().any(|row| row.growth.is_some()),
        "AAPL earnings trend rows should carry growth"
    );
}
