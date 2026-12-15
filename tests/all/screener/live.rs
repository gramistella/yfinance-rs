use crate::common::live_or_record_enabled;
use yfinance_rs::{
    EquityQuery, PredefinedScreener, Region, ResultOffset, ScreenerBuilder, ScreenerCount,
    ScreenerResponse, YfClient, equity_fields, screen,
};

/// Shape check for the predefined and custom screener endpoints. With
/// `YF_RECORD=1` it records the screener fixtures the offline screener tests
/// read.
#[tokio::test]
#[ignore = "hits live Yahoo Finance screener endpoints"]
async fn live_predefined_and_custom_smoke() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::default();
    let predefined = screen(&client, PredefinedScreener::DayGainers)
        .await
        .unwrap();
    assert_results_have_quotes("day gainers", &predefined);

    let query = EquityQuery::and(vec![
        equity_fields::REGION.eq(Region::Us),
        equity_fields::INTRADAY_PRICE.gt(0),
    ])
    .unwrap();
    let custom = ScreenerBuilder::equity(&client, query)
        .count(ScreenerCount::new(5).unwrap())
        .offset(ResultOffset::new(0))
        .fetch()
        .await
        .unwrap();
    assert_results_have_quotes("custom equity", &custom);
}

fn assert_results_have_quotes(label: &str, response: &ScreenerResponse) {
    let first = response
        .results
        .first()
        .unwrap_or_else(|| panic!("{label} results"));
    assert!(first.instrument.is_some(), "{label} instrument");
    assert!(first.price.is_some(), "{label} regularMarketPrice");
    assert!(first.market_cap.is_some(), "{label} marketCap");
}
