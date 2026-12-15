mod api;
mod model;

mod fetch;
mod wire;

pub use model::{
    EarningsTrendRow, PriceTarget, RecommendationRow, RecommendationSummary, UpgradeDowngradeRow,
};

use crate::core::{CallOptions, YfClient, YfError};
use paft::money::Currency;

pub(crate) struct InfoAnalysisParts {
    pub(crate) price_target: Option<PriceTarget>,
    pub(crate) recommendation_summary: Option<RecommendationSummary>,
}

/// A builder for fetching analyst-related data for a specific symbol.
pub struct AnalysisBuilder {
    client: YfClient,
    symbol: String,
    options: CallOptions,
}

impl AnalysisBuilder {
    /// Creates a new `AnalysisBuilder` for a given symbol.
    pub fn new(client: &YfClient, symbol: impl Into<String>) -> Self {
        Self {
            client: client.clone(),
            symbol: symbol.into(),
            options: CallOptions::default(),
        }
    }

    crate::core::impl_call_option_setters!();

    /// Fetches the analyst recommendation trend over time.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the data is malformed.
    pub async fn recommendations(&self) -> Result<Vec<RecommendationRow>, YfError> {
        api::recommendation_trend(&self.client, &self.symbol, &self.options).await
    }

    /// Fetches a summary of the latest analyst recommendations.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the data is malformed.
    pub async fn recommendations_summary(&self) -> Result<RecommendationSummary, YfError> {
        api::recommendation_summary(&self.client, &self.symbol, &self.options).await
    }

    /// Fetches the history of analyst upgrades and downgrades for the symbol.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the data is malformed.
    pub async fn upgrades_downgrades(&self) -> Result<Vec<UpgradeDowngradeRow>, YfError> {
        api::upgrades_downgrades(&self.client, &self.symbol, &self.options).await
    }

    /// Fetches the analyst price target summary.
    ///
    /// Provide `Some(currency)` to override the auto-resolved currency for this call;
    /// pass `None` to enrich currency metadata from Yahoo and infer only when needed.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the data is malformed.
    pub async fn analyst_price_target(
        &self,
        override_currency: Option<Currency>,
    ) -> Result<PriceTarget, YfError> {
        api::analyst_price_target(&self.client, &self.symbol, override_currency, &self.options)
            .await
    }

    /// Fetches earnings trend data.
    ///
    /// This includes earnings estimates, revenue estimates, EPS trends, and EPS revisions.
    /// Provide `Some(currency)` to override the auto-resolved currency for this call;
    /// pass `None` to enrich currency metadata from Yahoo and infer only when needed.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails or the data is malformed.
    pub async fn earnings_trend(
        &self,
        override_currency: Option<Currency>,
    ) -> Result<Vec<EarningsTrendRow>, YfError> {
        api::earnings_trend(&self.client, &self.symbol, override_currency, &self.options).await
    }
}

pub(crate) async fn price_target_and_recommendation_summary_from_quote_summary_raw(
    client: &YfClient,
    symbol: &str,
    override_currency: Option<Currency>,
    raw: &serde_json::value::RawValue,
    options: &CallOptions,
) -> Result<InfoAnalysisParts, YfError> {
    api::price_target_and_recommendation_summary_from_quote_summary_raw(
        client,
        symbol,
        override_currency,
        raw,
        options,
    )
    .await
}
