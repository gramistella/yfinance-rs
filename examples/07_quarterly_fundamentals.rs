use std::fmt::Display;
use yfinance_rs::{OptionLineItemExt, StatementPeriod, Ticker, YfClient};

fn display_opt<T: Display>(value: Option<&T>) -> String {
    value.map_or_else(|| "N/A".to_string(), ToString::to_string)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = YfClient::default();
    let ticker = Ticker::new(&client, "MSFT");

    println!("--- Fetching Quarterly Financial Statements for MSFT ---");
    let statements = ticker
        .financial_statements(StatementPeriod::Quarterly, None)
        .await?;

    println!("Latest quarterly income statement...");
    if let Some(latest) = statements.income_statement.first() {
        println!(
            "Latest quarterly revenue: {} (from {})",
            display_opt(latest.total_revenue.value()),
            latest.period
        );
    } else {
        println!("No quarterly income statement found.");
    }

    println!("\nLatest quarterly balance sheet...");
    if let Some(latest) = statements.balance_sheet.first() {
        println!(
            "Latest quarterly total assets: {} (from {})",
            display_opt(latest.total_assets.value()),
            latest.period
        );
    } else {
        println!("No quarterly balance sheet found.");
    }

    println!("\nLatest quarterly cash flow statement...");
    if let Some(latest) = statements.cashflow.first() {
        println!(
            "Latest quarterly operating cash flow: {} (from {})",
            display_opt(latest.operating_cashflow.value()),
            latest.period
        );
    } else {
        println!("No quarterly cash flow statement found.");
    }

    println!("\nFetching latest quarterly shares outstanding...");
    let shares = ticker.quarterly_shares().await?;
    if let Some(latest) = shares.first() {
        println!(
            "Latest quarterly shares outstanding: {} (from {})",
            latest.shares, latest.date
        );
    } else {
        println!("No quarterly shares outstanding found.");
    }

    Ok(())
}
