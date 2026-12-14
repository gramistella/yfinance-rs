use crate::common::live_or_record_enabled;
use yfinance_rs::{StatementPeriod, Ticker, YfClient};

const PERIODS: [StatementPeriod; 3] = [
    StatementPeriod::Annual,
    StatementPeriod::Quarterly,
    StatementPeriod::Ttm,
];

/// Fetches the statements of every period, which records one fixture for each.
async fn fetch_every_period(ticker: &Ticker) {
    for period in PERIODS {
        ticker.financial_statements(period, None).await.unwrap();
    }
}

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
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap()
        .balance_sheet;
    let latest = balance.first().expect("MSFT balance sheet rows");
    assert!(latest.total_assets.is_some(), "annualTotalAssets");
    assert!(
        latest.shares_outstanding.is_some(),
        "annualOrdinarySharesNumber"
    );

    let income = Ticker::new(&client, "TSCO.L")
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap()
        .income_statement;
    assert!(
        income.first().is_some_and(|row| row.net_income.is_some()),
        "TSCO.L annual income rows with net income"
    );

    let amzn = Ticker::new(&client, "AMZN");
    let ttm = amzn
        .financial_statements(StatementPeriod::Ttm, None)
        .await
        .unwrap();
    assert!(
        ttm.income_statement
            .first()
            .is_some_and(|row| row.net_income.is_some()),
        "AMZN TTM income with net income"
    );

    let earnings = amzn.earnings(None).await.unwrap();
    assert!(
        earnings.yearly.iter().any(|year| year.earnings.is_some()),
        "AMZN yearly earnings"
    );
    assert!(!earnings.quarterly_eps.is_empty(), "AMZN quarterly EPS");

    for sym in ["META", "MSFT"] {
        let calendar = Ticker::new(&client, sym).calendar().await.unwrap();
        assert!(
            !calendar.earnings_dates.is_empty(),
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
        fetch_every_period(&Ticker::new(&client, symbol)).await;
    }

    // LEN's fiscal year ends in November.
    Ticker::new(&client, "LEN")
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap();
}

/// Checks that the bank statements `bank_interest_expense.rs` reads still parse. With
/// `YF_RECORD=1` it records them.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_bank_income_statements_for_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();

    for symbol in ["JPM", "HSBC"] {
        fetch_every_period(&Ticker::new(&client, symbol)).await;
    }
}

/// Checks that the statements `net_income_and_equity_fields.rs` reads still parse. With
/// `YF_RECORD=1` it records them: DIS (minority interests), BAC (preferred dividends, common
/// equity), AVGO (acquisitions) and GOOG. Yahoo blocks the machine for over half an hour after
/// a burst of requests, so the requests are spaced out.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_net_income_and_equity_statements_for_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let pause = || tokio::time::sleep(std::time::Duration::from_secs(5));

    for symbol in ["DIS", "BAC", "AVGO", "GOOG"] {
        let t = Ticker::new(&client, symbol);
        for period in PERIODS {
            t.financial_statements(period, None).await.unwrap();
            pause().await;
        }
    }
}
