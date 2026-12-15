use crate::common::live_or_record_enabled;
use paft::money::{Currency, IsoCurrency};
use yfinance_rs::core::{Interval, Range};
use yfinance_rs::{OptionLineItemExt, StatementPeriod, Ticker, YfClient};

/// Checks that Yahoo still lists GS2C.DE in EUR with USD statements. With
/// `YF_RECORD=1` it records the quote, chart, timeseries and profile fixtures
/// that `offline_gs2c_dual_listing_currency` reads.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_gs2c_dual_listing_currency() -> Result<(), Box<dyn std::error::Error>> {
    if !live_or_record_enabled() {
        return Ok(());
    }

    let client = YfClient::builder().build()?;
    let ticker = Ticker::new(&client, "GS2C.DE");

    let fast = ticker.fast_info().await?;
    assert_eq!(fast.snapshot.currency.to_string(), "EUR");

    let history = ticker
        .history(Some(Range::D5), Some(Interval::D1), false)
        .await?;
    let history_currency = history.first().map(|bar| bar.currency.clone());
    assert_eq!(history_currency, Some(Currency::Iso(IsoCurrency::EUR)));

    let fundamentals = ticker
        .financial_statements(StatementPeriod::Annual, None)
        .await?;
    let fundamentals_currency = fundamentals
        .income_statement
        .first()
        .and_then(|row| row.total_revenue.value().map(|m| m.currency().clone()));
    assert_eq!(fundamentals_currency, Some(Currency::Iso(IsoCurrency::USD)));

    ticker.profile().await?;

    Ok(())
}
