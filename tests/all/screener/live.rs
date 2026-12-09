use crate::common::{assert_fields_parse, live_or_record_enabled};
use yfinance_rs::{
    EquityQuery, PredefinedScreener, Region, ResultOffset, ScreenerBuilder, ScreenerCount,
    ScreenerResponse, YfClient, equity_fields, screen_with_diagnostics,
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
    let predefined = screen_with_diagnostics(&client, PredefinedScreener::DayGainers)
        .await
        .unwrap();
    assert_fields_parse("predefined screener", &predefined.diagnostics);
    assert_results_have_quotes("day gainers", &predefined.data);

    let query = EquityQuery::and(vec![
        equity_fields::REGION.eq(Region::Us),
        equity_fields::INTRADAY_PRICE.gt(0),
    ])
    .unwrap();
    let custom = ScreenerBuilder::equity(&client, query)
        .count(ScreenerCount::new(5).unwrap())
        .offset(ResultOffset::new(0))
        .fetch_with_diagnostics()
        .await
        .unwrap();
    assert_fields_parse("custom screener", &custom.diagnostics);
    assert_results_have_quotes("custom equity", &custom.data);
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
