use paft::domain::Instrument;
use paft::market::responses::search::{SearchResponse, SearchResult};
use serde::Deserialize;
use serde_json::Value;
use url::Url;

use crate::core::CallOptions;
use crate::core::client::CacheEndpoint;
use crate::core::wire::WireValue;
use crate::core::yahoo_vocab::{parse_yahoo_exchange, parse_yahoo_quote_type};
use crate::{YfClient, YfError};

fn parse_search_body(body: &str) -> Result<SearchResponse, YfError> {
    let env: V1SearchEnvelope = serde_json::from_str(body).map_err(YfError::json)?;

    let quotes = env
        .quotes
        .ok_or_else(|| YfError::MissingData("search quotes missing".into()))?;

    Ok(SearchResponse {
        results: quotes.into_iter().filter_map(parse_search_quote).collect(),
        provider: (),
    })
}

/// Projects one quote into a result, or `None` when the symbol or quote type is unusable.
fn parse_search_quote(value: Value) -> Option<SearchResult> {
    let q = serde_json::from_value::<V1SearchQuote>(value).ok()?;
    let sym = q.symbol.as_ref()?.trim();
    if sym.is_empty() {
        return None;
    }

    let exchange = q
        .exchange
        .as_ref()
        .map(|exchange| exchange.trim())
        .filter(|exchange| !exchange.is_empty())
        .and_then(|exchange| parse_yahoo_exchange(exchange).ok());
    let kind = parse_yahoo_quote_type(q.quote_type.as_ref()?).ok()?;
    let instrument = match exchange {
        Some(exchange) => Instrument::from_symbol_and_exchange(sym, exchange, kind),
        None => Instrument::from_symbol(sym, kind),
    }
    .ok()?;

    Some(SearchResult {
        instrument,
        name: q.longname.as_ref().or(q.shortname.as_ref()).cloned(),
        provider: (),
    })
}

/* ---------------- Public API ---------------- */

/// Searches for symbols matching a query.
///
/// # Errors
///
/// Returns `YfError` if the query is empty, the network request fails, or the
/// response cannot be parsed.
pub async fn search(client: &YfClient, query: &str) -> Result<SearchResponse, YfError> {
    SearchBuilder::new(client, query).fetch().await
}

/// A builder for searching for tickers and other assets on Yahoo Finance.
#[derive(Debug)]
pub struct SearchBuilder {
    client: YfClient,
    base: Url,
    query: String,
    quotes_count: Option<u32>,
    lang: Option<String>,
    region: Option<String>,
    options: CallOptions,
}

impl SearchBuilder {
    /// Creates a new `SearchBuilder` for a given search query.
    ///
    /// # Panics
    ///
    /// This function will panic if the hardcoded `DEFAULT_BASE_SEARCH_V1` constant
    /// is not a valid URL. This indicates a bug within the crate itself.
    pub fn new(client: &YfClient, query: impl Into<String>) -> Self {
        Self {
            client: client.clone(),
            base: Url::parse(DEFAULT_BASE_SEARCH_V1).unwrap(),
            query: query.into(),
            quotes_count: Some(10),
            lang: None,
            region: None,
            options: CallOptions::default(),
        }
    }

    crate::core::impl_call_option_setters!();

    /// (For testing) Overrides the base URL for the search API.
    #[must_use]
    pub fn search_base(mut self, base: Url) -> Self {
        self.base = base;
        self
    }

    /// Sets the maximum number of quote results to return.
    #[must_use]
    pub const fn quotes_count(mut self, n: u32) -> Self {
        self.quotes_count = Some(n);
        self
    }

    /// Sets the language for the search results.
    #[must_use]
    pub fn lang(mut self, s: impl Into<String>) -> Self {
        self.lang = Some(s.into());
        self
    }

    /// Sets the region for the search results.
    #[must_use]
    pub fn region(mut self, s: impl Into<String>) -> Self {
        self.region = Some(s.into());
        self
    }

    /// Returns the configured language parameter, if any.
    #[must_use]
    pub fn lang_ref(&self) -> Option<&str> {
        self.lang.as_deref()
    }

    /// Returns the configured region parameter, if any.
    #[must_use]
    pub fn region_ref(&self) -> Option<&str> {
        self.region.as_deref()
    }

    /// Executes the search request.
    ///
    /// # Errors
    ///
    /// This method will return an error if the query is empty, the network request
    /// fails, the API returns a non-successful status code, or the response body
    /// cannot be parsed as a valid search result.
    pub async fn fetch(&self) -> Result<SearchResponse, crate::core::YfError> {
        let query = self.validate_query()?;
        let mut url = self.base.clone();
        Self::append_query_params(
            &mut url,
            query,
            self.quotes_count,
            self.lang.as_deref(),
            self.region.as_deref(),
        );

        let (body, _) = crate::core::net::fetch_text_with_auth_retry(
            &self.client,
            url,
            crate::core::net::AuthFetchConfig {
                auth_mode: crate::core::net::AuthMode::OptionalCrumb,
                cache_endpoint: CacheEndpoint::Search,
                options: &self.options,
                cache_body: None,
                endpoint: "search_v1",
                fixture_key: query,
                ext: "json",
                retry_on_invalid_crumb_body: true,
                cache_validator: Some(validate_search_body),
            },
            |url| {
                self.client
                    .http()
                    .get(url)
                    .header("accept", "application/json")
            },
        )
        .await?;

        parse_search_body(&body)
    }

    fn validate_query(&self) -> Result<&str, YfError> {
        let query = self.query.trim();
        if query.is_empty() {
            return Err(YfError::InvalidParams(
                "search query cannot be empty".into(),
            ));
        }
        Ok(query)
    }

    fn append_query_params(
        url: &mut Url,
        query: &str,
        quotes_count: Option<u32>,
        lang: Option<&str>,
        region: Option<&str>,
    ) {
        let mut qp = url.query_pairs_mut();
        qp.append_pair("q", query);
        if let Some(n) = quotes_count {
            qp.append_pair("quotesCount", &n.to_string());
        }
        if let Some(l) = lang {
            qp.append_pair("lang", l);
        }
        if let Some(r) = region {
            qp.append_pair("region", r);
        }
    }
}

fn validate_search_body(body: &str) -> Result<(), YfError> {
    let env: V1SearchEnvelope = serde_json::from_str(body).map_err(YfError::json)?;
    if env.quotes.is_some() {
        Ok(())
    } else {
        Err(YfError::MissingData("search quotes missing".into()))
    }
}

/* ---------------- Types returned by this module ---------------- */
// Local types removed in favor of paft::market::responses::search::{SearchResponse, SearchResult}

const DEFAULT_BASE_SEARCH_V1: &str = "https://query2.finance.yahoo.com/v1/finance/search";

/* ------------- Minimal serde mapping of /v1/finance/search ------------- */

#[derive(Deserialize)]
struct V1SearchEnvelope {
    #[allow(dead_code)]
    explains: Option<serde_json::Value>,
    #[allow(dead_code)]
    count: Option<i64>,
    quotes: Option<Vec<Value>>,
}

#[derive(Deserialize)]
struct V1SearchQuote {
    #[serde(default)]
    symbol: WireValue<String>,
    #[serde(default)]
    shortname: WireValue<String>,
    #[serde(default)]
    longname: WireValue<String>,
    #[serde(rename = "quoteType")]
    #[serde(default)]
    quote_type: WireValue<String>,
    #[serde(default)]
    exchange: WireValue<String>,
    #[allow(dead_code)]
    #[serde(rename = "exchDisp")]
    #[serde(default)]
    exch_disp: WireValue<String>,
    #[allow(dead_code)]
    #[serde(rename = "typeDisp")]
    #[serde(default)]
    type_disp: WireValue<String>,
}
