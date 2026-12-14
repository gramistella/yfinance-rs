use crate::{
    YfClient, YfError, YfResponse, analysis,
    core::client::normalize_symbol,
    core::{CallOptions, ProjectionContext, quotesummary},
    fundamentals,
    profile::Profile,
    ticker::Info,
};

const INFO_QUOTE_SUMMARY_MODULES: &str = "summaryDetail,defaultKeyStatistics,assetProfile,quoteType,fundProfile,financialData,recommendationTrend,calendarEvents";

/// Private helper to handle optional async results, logging errors in debug mode.
fn log_err_async<T>(res: Result<T, YfError>, name: &'static str, symbol: &str) -> Option<T> {
    match res {
        Ok(data) => Some(data),
        Err(e) => {
            crate::core::logging::trace_debug!(
                symbol,
                module = name,
                error = %e,
                "optional info module fetch failed"
            );
            #[cfg(not(feature = "tracing"))]
            let _ = (name, symbol, &e);
            None
        }
    }
}

pub(super) async fn fetch_info(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Info, YfError> {
    Ok(fetch_info_with_diagnostics(client, symbol, options)
        .await?
        .into_data())
}

pub(super) async fn fetch_info_with_diagnostics(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<YfResponse<Info>, YfError> {
    let symbol = normalize_symbol(symbol)?;
    let mut ctx = ProjectionContext::new("info");
    let (quote, quote_summary_parts) = fetch_info_parts(client, &symbol, options, &mut ctx).await?;
    let quote_summary = project_info_quote_summary_parts(&mut ctx, &symbol, quote_summary_parts)?;

    let key_statistics = quote.to_key_statistics_with_context(&mut ctx)?;
    let key_statistics = match quote_summary.key_statistics {
        Some(quote_summary) => {
            crate::core::quotes::merge_key_statistics(key_statistics, &quote_summary)
        }
        None => key_statistics,
    };
    let moving_averages = quote.to_moving_averages_with_context(&mut ctx)?;
    let moving_averages = match quote_summary.moving_averages {
        Some(quote_summary) => {
            crate::core::quotes::merge_moving_averages(moving_averages, &quote_summary)
        }
        None => moving_averages,
    };
    let snapshot = quote.to_snapshot_with_context(&mut ctx)?;
    let calendar = match quote_summary.calendar {
        Some(calendar) => Some(calendar),
        None => quote.calendar_fallback_with_context(&mut ctx)?,
    };

    Ok(ctx.finish(Info {
        snapshot,
        moving_averages,
        key_statistics,
        profile: quote_summary.profile,
        calendar,
        price_target: quote_summary.price_target,
        recommendation_summary: quote_summary.recommendation_summary,
    }))
}

struct InfoQuoteSummaryParts {
    key_statistics: Result<crate::core::quotes::QuoteSummaryKeyStatistics, YfError>,
    profile: Result<Profile, YfError>,
    analysis: Result<analysis::InfoAnalysisParts, YfError>,
    calendar: Result<Option<paft::fundamentals::statements::Calendar>, YfError>,
}

#[derive(Default)]
struct ProjectedInfoQuoteSummaryParts {
    key_statistics: Option<paft::fundamentals::statistics::KeyStatistics>,
    moving_averages: Option<crate::core::MovingAverages>,
    profile: Option<Profile>,
    price_target: Option<paft::fundamentals::analysis::PriceTarget>,
    recommendation_summary: Option<paft::fundamentals::analysis::RecommendationSummary>,
    calendar: Option<paft::fundamentals::statements::Calendar>,
}

fn project_info_quote_summary_parts(
    ctx: &mut ProjectionContext,
    symbol: &str,
    quote_summary_parts: Result<InfoQuoteSummaryParts, YfError>,
) -> Result<ProjectedInfoQuoteSummaryParts, YfError> {
    let parts = match quote_summary_parts {
        Ok(parts) => parts,
        Err(err) => {
            crate::core::logging::trace_debug!(
                symbol,
                module = "quote_summary",
                error = %err,
                "optional info module fetch failed"
            );
            #[cfg(not(feature = "tracing"))]
            let _ = (symbol, &err);
            return Ok(ProjectedInfoQuoteSummaryParts::default());
        }
    };

    let (key_statistics, moving_averages) =
        match log_err_async(parts.key_statistics, "key_statistics", symbol) {
            Some(key_statistics) => {
                let (key_statistics, moving_averages) = key_statistics
                    .into_key_statistics_and_moving_averages_with_context(ctx, symbol)?;
                (Some(key_statistics), Some(moving_averages))
            }
            None => (None, None),
        };
    let profile = log_err_async(parts.profile, "profile", symbol);
    let (price_target, recommendation_summary) = match parts.analysis {
        Ok(analysis) => (analysis.price_target, analysis.recommendation_summary),
        Err(err) => {
            crate::core::logging::trace_debug!(
                symbol,
                module = "analysis",
                error = %err,
                "optional info module fetch failed"
            );
            #[cfg(not(feature = "tracing"))]
            let _ = (symbol, &err);
            (None, None)
        }
    };
    let calendar = log_err_async(parts.calendar, "calendar", symbol).flatten();

    Ok(ProjectedInfoQuoteSummaryParts {
        key_statistics,
        moving_averages,
        profile,
        price_target,
        recommendation_summary,
        calendar,
    })
}

async fn fetch_info_parts(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
    ctx: &mut ProjectionContext,
) -> Result<
    (
        crate::core::quotes::V7QuoteNode,
        Result<InfoQuoteSummaryParts, YfError>,
    ),
    YfError,
> {
    let symbols = [symbol];
    let (quote_res, quote_summary_body_res) = tokio::join!(
        crate::core::quotes::fetch_v7_quote_values(client, &symbols, options),
        fetch_info_quote_summary_body(client, symbol, options)
    );

    let quote_values = quote_res?;
    let quote_nodes = crate::core::quotes::quote_nodes_from_values_with_context(
        client,
        &symbols,
        quote_values,
        ctx,
    )?;
    let quote = crate::core::quotes::required_quote_node_from_nodes(quote_nodes, symbol)?;
    let quote_summary_res = match quote_summary_body_res {
        Ok(body) => project_info_quote_summary_body(client, symbol, &body, options).await,
        Err(err) => Err(err),
    };
    Ok((quote, quote_summary_res))
}

async fn fetch_info_quote_summary_body(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<String, YfError> {
    quotesummary::fetch_body(client, symbol, INFO_QUOTE_SUMMARY_MODULES, "info", options).await
}

async fn project_info_quote_summary_body(
    client: &YfClient,
    symbol: &str,
    body: &str,
    options: &CallOptions,
) -> Result<InfoQuoteSummaryParts, YfError> {
    let raw = quotesummary::module_result_raw_value(body)?;

    Ok(InfoQuoteSummaryParts {
        key_statistics: crate::core::quotes::quote_summary_key_statistics_from_raw(raw),
        profile: crate::profile::load_profile_from_quote_summary_raw(client, symbol, raw),
        analysis: analysis::price_target_and_recommendation_summary_from_quote_summary_raw(
            client, symbol, None, raw, options,
        )
        .await,
        calendar: fundamentals::calendar_from_quote_summary_raw(raw),
    })
}
