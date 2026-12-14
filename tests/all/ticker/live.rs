use crate::common::{assert_fields_parse, live_or_record_enabled};
use yfinance_rs::core::{Action, Range};
use yfinance_rs::{Ticker, YfClient};

/// Shape check for the key-statistics quoteSummary modules (`summaryDetail`,
/// `defaultKeyStatistics`). With `YF_RECORD=1` it records the key-statistics
/// and `quote_v7` fixtures the offline key-statistics, unit-scale and
/// dividend-yield tests read.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_ticker_key_statistics_smoke_and_or_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();

    // (symbol, has equity stats (market cap, beta), has a forward dividend yield).
    // SPY is an ETF, so Yahoo sends no market cap or beta for it.
    let cases = [
        ("AAPL", true, true),
        ("MSFT", true, false),
        ("SAP", true, false),
        ("SBK.JO", true, false),
        ("SPY", false, false),
        ("TSCO.L", true, false),
    ];
    for (sym, has_equity_stats, has_dividend_yield) in cases {
        let stats = Ticker::new(&client, sym)
            .key_statistics_with_diagnostics()
            .await
            .unwrap();
        assert_fields_parse("key statistics", &stats.diagnostics);
        assert!(
            stats.data.fifty_two_week_high.is_some(),
            "{sym} summaryDetail.fiftyTwoWeekHigh"
        );
        if has_equity_stats {
            assert!(stats.data.market_cap.is_some(), "{sym} marketCap");
            assert!(stats.data.beta.is_some(), "{sym} beta");
        }
        if has_dividend_yield {
            assert!(
                stats.data.dividend_yield_forward.is_some(),
                "{sym} summaryDetail.dividendYield"
            );
        }
    }
}

/// Shape check for the options endpoint. With `YF_RECORD=1` it records
/// `options_v7_AAPL.json` and the chain for the nearest expiry.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_ticker_options_for_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let t = Ticker::new(&client, "AAPL");

    let expiries = t.options().await.unwrap();
    let first = *expiries.first().expect("AAPL option expirations");

    let chain = t.option_chain_with_diagnostics(Some(first)).await.unwrap();
    assert_fields_parse("options", &chain.diagnostics);
    let contract = chain
        .data
        .calls()
        .chain(chain.data.puts())
        .next()
        .expect("AAPL option contracts");
    assert_eq!(
        contract.expiration_at.map(|at| at.timestamp()),
        Some(first),
        "contracts match the requested expiration"
    );
    assert_eq!(contract.key.underlying.symbol.as_str(), "AAPL");
    assert!(
        contract.key.underlying.exchange.is_some(),
        "underlying quote exchange"
    );
}

/// Shape check for the shares timeseries. With `YF_RECORD=1` it records the
/// `timeseries_shares_*_MSFT` fixtures the offline shares tests read.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_ticker_shares_for_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let t = Ticker::new(&client, "MSFT");

    let annual = t.shares_with_diagnostics().await.unwrap();
    assert_fields_parse("annual shares", &annual.diagnostics);
    assert!(!annual.data.is_empty(), "annual share counts");

    let quarterly = t.quarterly_shares_with_diagnostics().await.unwrap();
    assert_fields_parse("quarterly shares", &quarterly.diagnostics);
    assert!(!quarterly.data.is_empty(), "quarterly share counts");
}

/// Shape check for the chart events of a fund. With `YF_RECORD=1` it records
/// `history_chart_VFINX.json`, which the offline capital-gains test reads.
/// Yahoo sent no `capitalGains` events for VFINX or other funds checked on
/// 2026-12-09, so only the events that do arrive are checked.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_ticker_capital_gains_for_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let actions = Ticker::new(&client, "VFINX")
        .actions_with_diagnostics(Some(Range::Max))
        .await
        .unwrap();

    assert_fields_parse("chart events", &actions.diagnostics);
    assert!(
        actions
            .data
            .iter()
            .any(|action| matches!(action, Action::Dividend { .. })),
        "VFINX dividends"
    );
}
