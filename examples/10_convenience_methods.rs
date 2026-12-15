#![recursion_limit = "256"]

use std::fmt::Display;
use yfinance_rs::core::{Action, Interval, Range};
use yfinance_rs::{OptionLineItemExt, StatementPeriod, Ticker, YfClient};

fn display_opt<T: Display>(value: Option<&T>) -> String {
    value.map_or_else(|| "N/A".to_string(), ToString::to_string)
}

fn display_action(action: &Action) -> String {
    match action {
        Action::Dividend { date, amount } => format!("dividend of {amount} on {date}"),
        Action::Split {
            date,
            numerator,
            denominator,
        } => format!("split {numerator}:{denominator} on {date}"),
        Action::CapitalGain { date, gain } => format!("capital gain of {gain} on {date}"),
        _ => "other corporate action".to_string(),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = YfClient::default();
    let ticker = Ticker::new(&client, "AAPL");

    println!("--- Ticker Quote (Convenience) ---");
    let quote = ticker.quote().await?;
    let vol = quote
        .day_volume
        .map(|v| format!(" (vol: {v})"))
        .unwrap_or_default();
    println!(
        "  {}: {} (prev_close: {}){}",
        quote.instrument,
        display_opt(quote.price.as_ref()),
        display_opt(quote.previous_close.as_ref()),
        vol
    );
    println!();

    println!("--- Ticker News (Convenience, default count) ---");
    let news = ticker.news().await?;
    println!("  Found {} articles with default settings.", news.len());
    if let Some(article) = news.first() {
        println!("  First article: {}", article.title);
    }
    println!();

    println!("--- Ticker History (Convenience, last 5 days) ---");
    let history = ticker
        .history(Some(Range::D5), Some(Interval::D1), false)
        .await?;
    if let Some(candle) = history.last() {
        println!(
            "  Last close on {}: {}",
            candle.ts.date_naive(),
            candle.ohlc.close
        );
    }
    println!();

    println!("--- Ticker Actions (Convenience, YTD) ---");
    let actions = ticker.actions(Some(Range::Ytd)).await?;
    println!(
        "  Found {} actions (dividends/splits/capital gains) YTD.",
        actions.len()
    );
    if let Some(action) = actions.last() {
        println!("  Most recent action: {}", display_action(action));
    }
    println!();

    println!("--- Annual Financials (Convenience) ---");
    let annual = ticker
        .financial_statements(StatementPeriod::Annual, None)
        .await?;
    if let Some(stmt) = annual.income_statement.first() {
        println!(
            "  Latest annual revenue: {}",
            display_opt(stmt.total_revenue.value())
        );
    }

    if let Some(stmt) = annual.balance_sheet.first() {
        println!(
            "  Latest annual assets: {}",
            display_opt(stmt.total_assets.value())
        );
    }

    if let Some(stmt) = annual.cashflow.first() {
        println!(
            "  Latest annual free cash flow: {}",
            display_opt(stmt.free_cash_flow.value())
        );
    }

    Ok(())
}
