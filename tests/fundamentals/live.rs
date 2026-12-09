#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_fundamentals_smoke() {
    // Mirrors the live/record pattern used elsewhere
    if !crate::common::live_or_record_enabled() {
        return;
    }

    let client = yfinance_rs::YfClient::builder().build().unwrap();

    // Use distinct symbols to avoid fixture clobbering since endpoint name is the same
    // ("fundamentals_api_<SYMBOL>.json")
    // income (quarterly)
    {
        let t = yfinance_rs::Ticker::new(&client, "AAPL");
        let _ = t.quarterly_income_stmt(None).await.unwrap();
    }
    // balance (annual)
    {
        let t = yfinance_rs::Ticker::new(&client, "MSFT");
        let _ = t.balance_sheet(None).await.unwrap();
    }
    // cashflow (annual)
    {
        let t = yfinance_rs::Ticker::new(&client, "GOOGL");
        let _ = t.cashflow(None).await.unwrap();
    }
    // earnings
    {
        let t = yfinance_rs::Ticker::new(&client, "AMZN");
        let _ = t.earnings(None).await.unwrap();
    }
    // calendar
    {
        let t = yfinance_rs::Ticker::new(&client, "META");
        let _ = t.calendar().await.unwrap();
    }

    if !crate::common::is_recording() {
        // If not recording, at least assert we got *some* data from live
        // (No strict expectations; shapes vary by company)
        let t = yfinance_rs::Ticker::new(&client, "AAPL");
        let income = t.quarterly_income_stmt(None).await.unwrap();
        assert!(!income.is_empty());
    }

    if !crate::common::is_recording() {
        let t = yfinance_rs::Ticker::new(&client, "MSFT");
        let balance_sheet = t.balance_sheet(None).await.unwrap();
        assert!(!balance_sheet.is_empty());
        assert!(balance_sheet[0].shares_outstanding.is_some());
    }
}

#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_fundamentals_for_record() {
    // Only run when actually recording; this populates fixtures for offline tests.
    if !crate::common::is_recording() {
        return;
    }

    let client = yfinance_rs::YfClient::builder().build().unwrap();

    let t2 = yfinance_rs::Ticker::new(&client, "MSFT");
    let _ = t2.balance_sheet(None).await;

    let t4 = yfinance_rs::Ticker::new(&client, "AMZN");
    let _ = t4.earnings(None).await;

    let t5 = yfinance_rs::Ticker::new(&client, "META");
    let _ = t5.calendar().await;

    // Also record annual income statement for TSCO.L used by currency inference offline test
    let t6 = yfinance_rs::Ticker::new(&client, "TSCO.L");
    let _ = t6.income_stmt(None).await;
}

/// Records every statement that `cached_rows.rs` compares with Tenable's cache.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_cached_rows_statements_for_record() {
    if !crate::common::is_recording() {
        return;
    }

    let client = yfinance_rs::YfClient::builder().build().unwrap();

    // GOOG, JPM and PGR use Yahoo's N, B and I statement templates; NVO reports in DKK; O is a
    // REIT with AFFO.
    for symbol in ["GOOG", "JPM", "PGR", "NVO", "O"] {
        let t = yfinance_rs::Ticker::new(&client, symbol);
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
    let len = yfinance_rs::Ticker::new(&client, "LEN");
    len.income_stmt(None).await.unwrap();
    len.balance_sheet(None).await.unwrap();
    len.cashflow(None).await.unwrap();
}

/// Records the bank income statements that `bank_interest_expense.rs` checks, without
/// re-recording the other statements of `live_cached_rows_statements_for_record`.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_bank_income_statements_for_record() {
    if !crate::common::is_recording() {
        return;
    }

    let client = yfinance_rs::YfClient::builder().build().unwrap();

    for symbol in ["JPM", "HSBC"] {
        let t = yfinance_rs::Ticker::new(&client, symbol);
        t.income_stmt(None).await.unwrap();
        t.quarterly_income_stmt(None).await.unwrap();
        t.ttm_income_stmt().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_ttm_statements_for_record() {
    if !crate::common::is_recording() {
        return;
    }

    let client = yfinance_rs::YfClient::builder().build().unwrap();

    // Backs `offline_ttm_income_reads_the_trailing_observation`.
    let amzn = yfinance_rs::Ticker::new(&client, "AMZN");
    let _ = amzn.ttm_income_stmt().await;
}
