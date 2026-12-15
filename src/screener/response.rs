use std::collections::BTreeMap;

use paft::domain::{Exchange, Instrument};
use paft::money::{Money, Price};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::query::{YahooExchangeCode, YahooQuoteType};
use crate::{
    YfError,
    core::{
        currency_resolver::ResolvedCurrencyUnit,
        wire::{JsonDecimal, JsonU64, WireValue},
        yahoo_vocab::{parse_yahoo_exchange, parse_yahoo_quote_type},
    },
};

/// Response from a Yahoo screener request.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScreenerResponse {
    /// Total count reported by Yahoo, when present.
    pub count: Option<u32>,
    /// Matching screener results.
    pub results: Vec<ScreenerResult>,
}

/// A single Yahoo screener result.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScreenerResult {
    /// Raw Yahoo symbol, preserved even when instrument construction fails.
    pub symbol: Option<String>,
    /// Provider-agnostic instrument identity when the symbol is valid.
    pub instrument: Option<Instrument>,
    /// Display name.
    pub name: Option<String>,
    /// Yahoo quote type.
    pub quote_type: Option<YahooQuoteType>,
    /// Provider-agnostic exchange when parsable by paft.
    pub exchange: Option<Exchange>,
    /// Yahoo exchange code when supported by the typed API.
    pub yahoo_exchange: Option<YahooExchangeCode>,
    /// Raw exchange string from Yahoo.
    pub raw_exchange: Option<String>,
    /// Display exchange name.
    pub exchange_display: Option<String>,
    /// Display quote type name.
    pub type_display: Option<String>,
    /// Last market price.
    pub price: Option<Price>,
    /// Regular market change percent, in percentage points.
    pub regular_market_change_percent: Option<f64>,
    /// Regular market volume.
    pub regular_market_volume: Option<u64>,
    /// Market capitalization as money when Yahoo supplies currency.
    pub market_cap: Option<Money>,
    /// Additional Yahoo screener fields not represented above.
    pub fields: BTreeMap<String, Value>,
}

pub(super) fn parse_screener_body(body: &str) -> Result<ScreenerResponse, YfError> {
    let env: WireEnvelope = serde_json::from_str(body).map_err(YfError::json)?;
    reject_screener_error(&env)?;

    let result = env
        .finance
        .result
        .and_then(|result| result.into_iter().next())
        .ok_or_else(|| YfError::MissingData("screener result missing".into()))?;

    let count = result.count.and_then(|count| u32::try_from(count).ok());
    let results = result
        .quotes
        .ok_or_else(|| YfError::MissingData("screener quotes missing".into()))?
        .into_iter()
        .filter_map(|quote| serde_json::from_value::<WireQuote>(quote).ok())
        .map(WireQuote::project)
        .collect();

    Ok(ScreenerResponse { count, results })
}

pub(super) fn validate_screener_body(body: &str) -> Result<(), YfError> {
    let env: WireEnvelope = serde_json::from_str(body).map_err(YfError::json)?;
    reject_screener_error(&env)
}

fn reject_screener_error(env: &WireEnvelope) -> Result<(), YfError> {
    if let Some(error) = env.finance.error.as_ref() {
        return Err(YfError::Api(error.to_string()));
    }

    Ok(())
}

#[derive(Debug, Deserialize)]
struct WireEnvelope {
    finance: WireFinance,
}

#[derive(Debug, Deserialize)]
struct WireFinance {
    result: Option<Vec<WireResult>>,
    error: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct WireResult {
    count: Option<i64>,
    quotes: Option<Vec<Value>>,
}

#[derive(Debug, Deserialize)]
struct WireQuote {
    #[serde(default)]
    symbol: WireValue<String>,
    #[serde(rename = "shortName")]
    #[serde(default)]
    short_name: WireValue<String>,
    #[serde(rename = "longName")]
    #[serde(default)]
    long_name: WireValue<String>,
    #[serde(rename = "quoteType")]
    #[serde(default)]
    quote_type: WireValue<String>,
    #[serde(default)]
    exchange: WireValue<String>,
    #[serde(rename = "exchDisp")]
    #[serde(default)]
    exchange_display: WireValue<String>,
    #[serde(rename = "typeDisp")]
    #[serde(default)]
    type_display: WireValue<String>,
    #[serde(rename = "regularMarketPrice")]
    #[serde(default)]
    regular_market_price: WireValue<f64>,
    #[serde(rename = "regularMarketChangePercent")]
    #[serde(default)]
    regular_market_change_percent: WireValue<f64>,
    #[serde(rename = "regularMarketVolume")]
    #[serde(default)]
    regular_market_volume: WireValue<JsonU64>,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    market_cap: WireValue<JsonDecimal>,
    #[serde(default)]
    currency: WireValue<String>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

struct ScreenerWireFields {
    symbol: Option<String>,
    short_name: Option<String>,
    long_name: Option<String>,
    quote_type_raw: Option<String>,
    exchange_raw: Option<String>,
    exchange_display: Option<String>,
    type_display: Option<String>,
    regular_market_price: Option<f64>,
    regular_market_change_percent: Option<f64>,
    regular_market_volume: Option<u64>,
    market_cap: Option<paft::Decimal>,
    currency_raw: Option<String>,
}

impl WireQuote {
    fn fields(&self) -> ScreenerWireFields {
        ScreenerWireFields {
            symbol: self.symbol.as_ref().cloned(),
            short_name: self.short_name.as_ref().cloned(),
            long_name: self.long_name.as_ref().cloned(),
            quote_type_raw: self.quote_type.as_ref().cloned(),
            exchange_raw: self.exchange.as_ref().cloned(),
            exchange_display: self.exchange_display.as_ref().cloned(),
            type_display: self.type_display.as_ref().cloned(),
            regular_market_price: self.regular_market_price.as_ref().copied(),
            regular_market_change_percent: self.regular_market_change_percent.as_ref().copied(),
            regular_market_volume: self
                .regular_market_volume
                .as_ref()
                .copied()
                .map(JsonU64::into_u64),
            market_cap: self
                .market_cap
                .as_ref()
                .copied()
                .map(JsonDecimal::into_decimal),
            currency_raw: self.currency.as_ref().cloned(),
        }
    }

    fn project(self) -> ScreenerResult {
        let wire = self;
        let fields = wire.fields();

        let quote_type = fields
            .quote_type_raw
            .as_deref()
            .and_then(YahooQuoteType::parse);
        let asset_kind = fields
            .quote_type_raw
            .as_deref()
            .and_then(nonempty)
            .and_then(|value| {
                quote_type
                    .map(YahooQuoteType::asset_kind)
                    .or_else(|| parse_yahoo_quote_type(value).ok())
            });
        let exchange = fields
            .exchange_raw
            .as_deref()
            .and_then(nonempty)
            .and_then(|exchange| parse_yahoo_exchange(exchange).ok());
        let yahoo_exchange = fields
            .exchange_raw
            .as_deref()
            .and_then(YahooExchangeCode::parse);
        let instrument = project_instrument(fields.symbol.as_deref(), asset_kind, exchange.clone());

        let currency = fields
            .currency_raw
            .as_deref()
            .and_then(nonempty)
            .and_then(ResolvedCurrencyUnit::from_code);
        let price = fields.regular_market_price.and_then(|value| {
            currency
                .as_ref()
                .and_then(|unit| ResolvedCurrencyUnit::price_from_f64(unit, value))
        });
        let market_cap = fields.market_cap.and_then(|value| {
            currency
                .as_ref()
                .and_then(|unit| unit.major_unit().money_from_decimal(value).ok())
        });

        ScreenerResult {
            symbol: fields.symbol,
            instrument,
            name: fields.short_name.or(fields.long_name),
            quote_type,
            exchange,
            yahoo_exchange,
            raw_exchange: fields.exchange_raw,
            exchange_display: fields.exchange_display,
            type_display: fields.type_display,
            price,
            regular_market_change_percent: fields.regular_market_change_percent,
            regular_market_volume: fields.regular_market_volume,
            market_cap,
            fields: wire.extra,
        }
    }
}

fn project_instrument(
    symbol: Option<&str>,
    asset_kind: Option<paft::domain::AssetKind>,
    exchange: Option<Exchange>,
) -> Option<Instrument> {
    let symbol = symbol.and_then(nonempty)?;
    let asset_kind = asset_kind?;

    match exchange {
        Some(exchange) => Instrument::from_symbol_and_exchange(symbol, exchange, asset_kind),
        None => Instrument::from_symbol(symbol, asset_kind),
    }
    .ok()
}

fn nonempty(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty()).then_some(value)
}
