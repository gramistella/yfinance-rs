use crate::common::{assert_fields_parse, live_or_record_enabled};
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

    let trend = aapl.recommendations_with_diagnostics().await.unwrap();
    assert_fields_parse("recommendationTrend", &trend.diagnostics);
    let latest = trend.data.first().expect("AAPL recommendation trend rows");
    assert!(latest.buy.is_some() && latest.hold.is_some() && latest.sell.is_some());

    let summary = Ticker::new(&client, "MSFT")
        .recommendations_summary_with_diagnostics()
        .await
        .unwrap();
    assert_fields_parse("recommendationTrend,financialData", &summary.diagnostics);
    assert!(summary.data.latest_period.is_some());
    assert!(
        summary.data.mean.is_some(),
        "financialData.recommendationMean"
    );

    let upgrades = Ticker::new(&client, "GOOGL")
        .upgrades_downgrades_with_diagnostics()
        .await
        .unwrap();
    assert_fields_parse("upgradeDowngradeHistory", &upgrades.diagnostics);
    let latest = upgrades.data.first().expect("GOOGL upgrade/downgrade rows");
    assert!(latest.firm.is_some() && latest.to_grade.is_some() && latest.action.is_some());

    let earnings_trend = aapl.earnings_trend_with_diagnostics(None).await.unwrap();
    assert_fields_parse("earningsTrend", &earnings_trend.diagnostics);
    assert!(
        earnings_trend.data.iter().any(|row| row.growth.is_some()),
        "AAPL earnings trend rows should carry growth"
    );
}
