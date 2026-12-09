use crate::common::{assert_fields_parse, live_or_record_enabled};
use yfinance_rs::core::conversions::money_to_f64;
use yfinance_rs::{HistoryBuilder, Interval, Range, YfClient};

/// Shape check for the chart endpoint (history, download and actions read the
/// same response). With `YF_RECORD=1` it records the `history_chart_*`
/// fixtures the offline history, download and ticker tests read.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_history_smoke_and_or_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();

    for sym in ["AAPL", "MSFT", "TSCO.L"] {
        let bars = HistoryBuilder::new(&client, sym)
            .fetch_with_diagnostics()
            .await
            .unwrap();
        assert_fields_parse("chart", &bars.diagnostics);
        let bar = bars.data.first().expect("daily candles");
        assert!(money_to_f64(&bar.ohlc.open) > 0.0 && money_to_f64(&bar.ohlc.close) > 0.0);
        assert!(bar.volume.is_some(), "{sym} volume");
    }

    let intraday = HistoryBuilder::new(&client, "IBM")
        .range(Range::D5)
        .interval(Interval::I5m)
        .fetch_with_diagnostics()
        .await
        .unwrap();
    assert_fields_parse("intraday chart", &intraday.diagnostics);
    assert!(
        intraday.data.len() > 100,
        "five days of 5-minute IBM candles"
    );
}
