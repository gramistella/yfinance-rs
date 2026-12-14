use crate::common::{assert_fields_parse, live_or_record_enabled};
use yfinance_rs::{Ticker, YfClient};

/// Shape check for the fundamentals timeseries and the `earnings` and
/// `calendarEvents` quoteSummary modules. With `YF_RECORD=1` it records the
/// fixtures the offline fundamentals, currency and info tests read.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_fundamentals_smoke_and_or_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();

    let balance = Ticker::new(&client, "MSFT")
        .balance_sheet_with_diagnostics(None)
        .await
        .unwrap();
    assert_fields_parse("timeseries balance sheet", &balance.diagnostics);
    let latest = balance.data.first().expect("MSFT balance sheet rows");
    assert!(latest.total_assets.is_some(), "annualTotalAssets");
    assert!(
        latest.shares_outstanding.is_some(),
        "annualOrdinarySharesNumber"
    );

    let income = Ticker::new(&client, "TSCO.L")
        .income_stmt_with_diagnostics(None)
        .await
        .unwrap();
    assert_fields_parse("timeseries income statement", &income.diagnostics);
    assert!(
        income
            .data
            .first()
            .is_some_and(|row| row.net_income.is_some()),
        "TSCO.L annual income rows with net income"
    );

    let amzn = Ticker::new(&client, "AMZN");
    let ttm = amzn.ttm_income_stmt().await.unwrap();
    assert!(
        ttm.is_some_and(|row| row.net_income.is_some()),
        "AMZN trailing income with net income"
    );

    let earnings = amzn.earnings_with_diagnostics(None).await.unwrap();
    assert_fields_parse("earnings", &earnings.diagnostics);
    assert!(
        earnings
            .data
            .yearly
            .iter()
            .any(|year| year.earnings.is_some()),
        "AMZN yearly earnings"
    );
    assert!(
        !earnings.data.quarterly_eps.is_empty(),
        "AMZN quarterly EPS"
    );

    for sym in ["META", "MSFT"] {
        let calendar = Ticker::new(&client, sym)
            .calendar_with_diagnostics()
            .await
            .unwrap();
        assert_fields_parse("calendarEvents", &calendar.diagnostics);
        assert!(
            !calendar.data.earnings_dates.is_empty(),
            "{sym} calendar earnings dates"
        );
    }
}

/// Checks that every statement `cached_rows.rs` compares with Tenable's cache
/// still parses (each call fails on an unparseable response). With
/// `YF_RECORD=1` it records those statements.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_cached_rows_statements_for_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();

    // GOOG, JPM and PGR use Yahoo's N, B and I statement templates; NVO reports in DKK; O is a
    // REIT with AFFO.
    for symbol in ["GOOG", "JPM", "PGR", "NVO", "O"] {
        let t = Ticker::new(&client, symbol);
        t.income_stmt(None).await.unwrap();
        t.quarterly_income_stmt(None).await.unwrap();
        t.ttm_income_stmt().await.unwrap();
        t.balance_sheet(None).await.unwrap();
        t.quarterly_balance_sheet(None).await.unwrap();
        t.cashflow(None).await.unwrap();
        t.quarterly_cashflow(None).await.unwrap();
        t.ttm_cashflow().await.unwrap();
    }

    // LEN's fiscal year ends in November.
    let len = Ticker::new(&client, "LEN");
    len.income_stmt(None).await.unwrap();
    len.balance_sheet(None).await.unwrap();
    len.cashflow(None).await.unwrap();
}

/// Checks that the bank income statements `bank_interest_expense.rs` reads
/// still parse. With `YF_RECORD=1` it records them without re-recording the
/// other statements of `live_cached_rows_statements_for_record`.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_bank_income_statements_for_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();

    for symbol in ["JPM", "HSBC"] {
        let t = Ticker::new(&client, symbol);
        t.income_stmt(None).await.unwrap();
        t.quarterly_income_stmt(None).await.unwrap();
        t.ttm_income_stmt().await.unwrap();
    }
}

/// Checks that the statements `net_income_and_equity_fields.rs` reads still parse. With
/// `YF_RECORD=1` it records them: every statement of DIS (minority interests), BAC (preferred
/// dividends, common equity) and AVGO (acquisitions), and GOOG's income statements, without
/// re-recording GOOG's other statements. Yahoo blocks the machine for over half an hour after
/// a burst of requests, so the requests are spaced out.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_net_income_and_equity_statements_for_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let pause = || tokio::time::sleep(std::time::Duration::from_secs(5));

    for symbol in ["DIS", "BAC", "AVGO"] {
        let t = Ticker::new(&client, symbol);
        t.balance_sheet(None).await.unwrap();
        pause().await;
        t.quarterly_balance_sheet(None).await.unwrap();
        pause().await;
        t.cashflow(None).await.unwrap();
        pause().await;
        t.quarterly_cashflow(None).await.unwrap();
        pause().await;
        t.ttm_cashflow().await.unwrap();
        pause().await;
    }
    for symbol in ["DIS", "BAC", "AVGO", "GOOG"] {
        let t = Ticker::new(&client, symbol);
        t.income_stmt(None).await.unwrap();
        pause().await;
        t.quarterly_income_stmt(None).await.unwrap();
        pause().await;
        t.ttm_income_stmt().await.unwrap();
        pause().await;
    }
}
