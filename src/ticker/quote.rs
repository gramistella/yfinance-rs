use crate::core::{CallOptions, YfClient, YfError, models::Quote, quotes};
use paft::fundamentals::statistics::KeyStatistics;

use super::FastInfo;

fn log_err<T>(res: Result<T, YfError>, name: &'static str, symbol: &str) -> Option<T> {
    match res {
        Ok(data) => Some(data),
        Err(e) => {
            crate::core::logging::trace_debug!(
                symbol,
                module = name,
                error = %e,
                "optional key statistics module fetch failed"
            );
            #[cfg(not(feature = "tracing"))]
            let _ = (name, symbol, &e);
            None
        }
    }
}

pub async fn fetch_quote(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Quote, YfError> {
    let symbols = [symbol];
    let results = quotes::fetch_v7_quote_values(client, &symbols, options).await?;
    let nodes = quotes::quote_nodes_from_values(client, &symbols, results);
    let result = quotes::required_quote_node_from_nodes(nodes, symbol)?;

    result.to_quote()
}

pub async fn fetch_fast_info(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<FastInfo, YfError> {
    let symbols = [symbol];
    let results = quotes::fetch_v7_quote_values(client, &symbols, options).await?;
    let nodes = quotes::quote_nodes_from_values(client, &symbols, results);
    let result = quotes::required_quote_node_from_nodes(nodes, symbol)?;

    result.to_fast_info()
}

pub async fn fetch_key_statistics(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<KeyStatistics, YfError> {
    let symbols = [symbol];
    let (quote_res, quote_summary_res) = tokio::join!(
        quotes::fetch_v7_quote_values(client, &symbols, options),
        quotes::fetch_quote_summary_key_statistics(client, symbol, options)
    );

    let values = quote_res?;
    if values.is_empty() {
        return Err(YfError::MissingData(format!(
            "no quote result found for symbol {symbol}"
        )));
    }
    let nodes = quotes::quote_nodes_from_values(client, &symbols, values);
    let stats = match quotes::first_quote_node_from_nodes(nodes) {
        Some(result) => result.to_key_statistics(),
        None => KeyStatistics::default(),
    };

    Ok(
        match log_err(quote_summary_res, "quote_summary_key_statistics", symbol) {
            Some(quote_summary) => {
                quotes::merge_key_statistics(stats, &quote_summary.into_key_statistics())
            }
            None => stats,
        },
    )
}
