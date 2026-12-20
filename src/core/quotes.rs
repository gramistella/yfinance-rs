// src/core/quotes.rs
use std::borrow::Cow;

use futures::{StreamExt, stream};
use serde::Deserialize;
use serde_json::Value;
use url::Url;

use crate::{
    YfClient, YfError,
    core::{
        CallOptions,
        client::{CacheEndpoint, normalize_symbols},
        conversions::{decimal_from_f64, i64_to_date, i64_to_datetime, quantity_from_u64},
        currency_resolver::{CurrencyHints, ResolvedCurrencyUnit},
        models::{FastInfo, MovingAverages},
        net,
        projection::wire_raw,
        quotesummary,
        wire::{
            JsonDecimal, JsonU64, RawDate, RawDecimal, RawNum, RawNumU64, WireField, WireValue,
        },
        yahoo_vocab::{first_parsed_yahoo_exchange, parse_yahoo_quote_type},
    },
};
use paft::Decimal;
use paft::aggregates::Snapshot;
use paft::domain::{Exchange, Instrument, MarketState};
use paft::fundamentals::statements::Calendar;
use paft::fundamentals::statistics::KeyStatistics;
use paft::market::orderbook::BookLevel;
use paft::market::quote::Quote;
use paft::money::{Currency, PriceAmount};

const KEY_STATISTICS_MODULES: &str = "summaryDetail,defaultKeyStatistics";
const MAX_V7_QUOTE_SYMBOLS_PER_REQUEST: usize = 100;
const MAX_V7_QUOTE_URL_BYTES: usize = 1_800;
// Live probes plateaued at 12 concurrent quote chunks; 16 added burst without improving latency.
const MAX_V7_QUOTE_CONCURRENT_REQUESTS: usize = 12;

// Centralized wire model for the v7 quote API
#[derive(Deserialize)]
pub struct V7Envelope {
    #[serde(rename = "quoteResponse")]
    pub(crate) quote_response: Option<V7QuoteResponse>,
}

#[derive(Deserialize)]
pub struct V7QuoteResponse {
    pub(crate) result: Option<Vec<Value>>,
    pub(crate) error: Option<V7Error>,
}

#[derive(Deserialize)]
pub struct V7Error {
    pub(crate) description: String,
}

#[derive(Deserialize, Clone)]
pub struct V7QuoteNode {
    #[serde(default)]
    pub(crate) symbol: WireValue<String>,
    #[serde(rename = "quoteType")]
    #[serde(default)]
    pub(crate) quote_type: WireValue<String>,
    #[serde(rename = "shortName")]
    #[serde(default)]
    pub(crate) short_name: WireValue<String>,
    #[serde(rename = "longName")]
    #[serde(default)]
    pub(crate) long_name: WireValue<String>,
    #[serde(rename = "regularMarketPrice")]
    #[serde(default)]
    pub(crate) regular_market_price: WireValue<f64>,
    #[serde(rename = "regularMarketOpen")]
    #[serde(default)]
    pub(crate) regular_market_open: WireValue<f64>,
    #[serde(rename = "regularMarketDayHigh")]
    #[serde(default)]
    pub(crate) regular_market_day_high: WireValue<f64>,
    #[serde(rename = "regularMarketDayLow")]
    #[serde(default)]
    pub(crate) regular_market_day_low: WireValue<f64>,
    #[serde(rename = "regularMarketPreviousClose")]
    #[serde(default)]
    pub(crate) regular_market_previous_close: WireValue<f64>,
    #[serde(rename = "regularMarketVolume")]
    #[serde(default)]
    pub(crate) regular_market_volume: WireValue<JsonU64>,
    #[serde(default)]
    pub(crate) bid: WireValue<f64>,
    #[serde(rename = "bidSize")]
    #[serde(default)]
    pub(crate) bid_size: WireValue<JsonU64>,
    #[serde(default)]
    pub(crate) ask: WireValue<f64>,
    #[serde(rename = "askSize")]
    #[serde(default)]
    pub(crate) ask_size: WireValue<JsonU64>,
    #[serde(rename = "regularMarketTime")]
    #[serde(default)]
    pub(crate) regular_market_time: WireValue<i64>,
    #[serde(rename = "averageDailyVolume3Month")]
    #[serde(default)]
    pub(crate) average_daily_volume_3_month: WireValue<JsonU64>,
    #[serde(rename = "fiftyDayAverage")]
    #[serde(default)]
    pub(crate) fifty_day_average: WireValue<f64>,
    #[serde(rename = "twoHundredDayAverage")]
    #[serde(default)]
    pub(crate) two_hundred_day_average: WireValue<f64>,
    #[serde(rename = "fiftyTwoWeekHigh")]
    #[serde(default)]
    pub(crate) fifty_two_week_high: WireValue<f64>,
    #[serde(rename = "fiftyTwoWeekLow")]
    #[serde(default)]
    pub(crate) fifty_two_week_low: WireValue<f64>,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    pub(crate) market_cap: WireValue<JsonDecimal>,
    #[serde(rename = "sharesOutstanding")]
    #[serde(default)]
    pub(crate) shares_outstanding: WireValue<JsonU64>,
    #[serde(rename = "epsTrailingTwelveMonths")]
    #[serde(default)]
    pub(crate) eps_trailing_twelve_months: WireValue<f64>,
    #[serde(rename = "trailingPE")]
    #[serde(default)]
    pub(crate) trailing_pe: WireValue<f64>,
    #[serde(rename = "trailingAnnualDividendYield")]
    #[serde(default)]
    pub(crate) trailing_annual_dividend_yield: WireValue<f64>,
    #[serde(rename = "dividendRate")]
    #[serde(default)]
    pub(crate) dividend_rate: WireValue<f64>,
    #[serde(rename = "dividendYield")]
    #[serde(default)]
    pub(crate) dividend_yield: WireValue<f64>,
    #[serde(default)]
    pub(crate) beta: WireValue<f64>,
    #[serde(rename = "dividendDate")]
    #[serde(default)]
    pub(crate) dividend_date: WireValue<i64>,
    #[serde(default)]
    pub(crate) currency: WireValue<String>,
    #[serde(rename = "financialCurrency")]
    #[serde(default)]
    pub(crate) financial_currency: WireValue<String>,
    #[serde(rename = "fullExchangeName")]
    #[serde(default)]
    pub(crate) full_exchange_name: WireValue<String>,
    #[serde(default)]
    pub(crate) exchange: WireValue<String>,
    #[serde(default)]
    pub(crate) market: WireValue<String>,
    #[serde(rename = "marketCapFigureExchange")]
    #[serde(default)]
    pub(crate) market_cap_figure_exchange: WireValue<String>,
    #[serde(rename = "marketState")]
    #[serde(default)]
    pub(crate) market_state: WireValue<String>,
}

fn required_wire_str<'a>(
    value: &'a WireValue<String>,
    field: &'static str,
) -> Result<&'a str, YfError> {
    match value {
        WireValue::Valid(value) => nonempty(value)
            .ok_or_else(|| YfError::MissingData(format!("v7 quote node missing {field}"))),
        WireValue::Missing => Err(YfError::MissingData(format!(
            "v7 quote node missing {field}"
        ))),
        WireValue::Invalid(details) => Err(invalid_quote_field(value, field, &details.to_string())),
    }
}

fn invalid_quote_field(symbol: &WireValue<String>, field: &str, details: &str) -> YfError {
    if field == "symbol" {
        YfError::InvalidData(format!(
            "invalid v7 quote symbol {:?}: {details}",
            symbol.as_str().unwrap_or_default()
        ))
    } else {
        YfError::InvalidData(format!("invalid v7 quote {field}: {details}"))
    }
}

struct V7KeyStatisticsFields {
    market_cap: Option<Decimal>,
    shares_outstanding: Option<u64>,
    eps_trailing_twelve_months: Option<f64>,
    trailing_pe: Option<f64>,
    dividend_rate: Option<f64>,
    trailing_annual_dividend_yield: Option<f64>,
    dividend_yield: Option<f64>,
    fifty_two_week_high: Option<f64>,
    fifty_two_week_low: Option<f64>,
    average_daily_volume_3m: Option<u64>,
    beta: Option<f64>,
}

impl V7QuoteNode {
    fn currency_units(&self) -> QuoteCurrencyUnits {
        QuoteCurrencyUnits::from_quote_node(self)
    }

    fn exchange(&self) -> Option<Exchange> {
        first_parsed_yahoo_exchange(
            [
                self.full_exchange_name.as_str(),
                self.exchange.as_str(),
                self.market.as_str(),
                self.market_cap_figure_exchange.as_str(),
            ]
            .into_iter()
            .map(|value| value.and_then(nonempty)),
        )
    }

    fn instrument(&self, exchange: Option<Exchange>) -> Result<Instrument, YfError> {
        let sym = required_wire_str(&self.symbol, "symbol")?;
        let quote_type = required_wire_str(&self.quote_type, "quoteType")?;
        let kind = parse_yahoo_quote_type(quote_type)
            .map_err(|err| invalid_quote_field(&self.symbol, "quoteType", &err.to_string()))?;

        let instrument = match exchange {
            Some(ex) => Instrument::from_symbol_and_exchange(sym, ex, kind),
            None => Instrument::from_symbol(sym, kind),
        };

        instrument.map_err(|err| invalid_quote_field(&self.symbol, "symbol", &err.to_string()))
    }

    fn positive_book_level(
        price: Option<f64>,
        size: Option<u64>,
        currencies: &QuoteCurrencyUnits,
    ) -> Option<BookLevel> {
        let price = price.filter(|p| p.is_finite() && *p > 0.0)?;
        let price = currencies.quote_price_amount(Some(price))?;
        Some(BookLevel::new(price, size.and_then(quantity_from_u64)))
    }

    fn market_state(&self) -> Option<MarketState> {
        let value = self
            .market_state
            .as_ref()
            .and_then(|value| nonempty(value))?;
        value.parse().ok()
    }

    fn as_of(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        let timestamp = self.regular_market_time.as_ref().copied()?;
        i64_to_datetime(timestamp).ok()
    }

    pub(crate) fn to_snapshot(&self) -> Result<Snapshot, YfError> {
        let exchange = self.exchange();
        let currencies = self.currency_units();
        let currency = currencies
            .quote_currency()
            .map_err(|issue| YfError::InvalidData(format!("invalid snapshot currency: {issue}")))?;
        let name = self
            .long_name
            .as_ref()
            .or(self.short_name.as_ref())
            .cloned();

        Ok(Snapshot {
            instrument: self.instrument(exchange)?,
            name,
            market_state: self.market_state(),
            as_of: self.as_of(),
            currency,
            last: currencies.quote_price_amount(self.regular_market_price.as_ref().copied()),
            previous_close: currencies
                .quote_price_amount(self.regular_market_previous_close.as_ref().copied()),
            open: currencies.quote_price_amount(self.regular_market_open.as_ref().copied()),
            day_high: currencies.quote_price_amount(self.regular_market_day_high.as_ref().copied()),
            day_low: currencies.quote_price_amount(self.regular_market_day_low.as_ref().copied()),
            volume: self
                .regular_market_volume
                .as_ref()
                .copied()
                .map(JsonU64::into_u64)
                .and_then(quantity_from_u64),
            provider: (),
        })
    }

    pub(crate) fn to_fast_info(&self) -> Result<FastInfo, YfError> {
        Ok(FastInfo {
            snapshot: self.to_snapshot()?,
            moving_averages: self.to_moving_averages(),
        })
    }

    pub(crate) fn to_moving_averages(&self) -> MovingAverages {
        let currencies = self.currency_units();

        MovingAverages {
            fifty_day: currencies.quote_price(self.fifty_day_average.as_ref().copied()),
            two_hundred_day: currencies.quote_price(self.two_hundred_day_average.as_ref().copied()),
        }
    }

    pub(crate) fn to_key_statistics(&self) -> KeyStatistics {
        let currencies = self.currency_units();
        let fields = self.key_statistics_fields();

        KeyStatistics {
            as_of: self.as_of(),
            market_cap: currencies.quote_money(fields.market_cap),
            shares_outstanding: fields.shares_outstanding,
            eps_trailing_twelve_months: currencies
                .financial_price(fields.eps_trailing_twelve_months),
            pe_trailing_twelve_months: fields.trailing_pe.and_then(decimal_from_f64),
            dividend_per_share_forward: currencies.quote_major_price(fields.dividend_rate),
            dividend_yield_trailing: fields
                .trailing_annual_dividend_yield
                .and_then(decimal_from_f64),
            // Yahoo v7 returns trailingAnnualDividendYield as a decimal fraction,
            // but dividendYield as percent points. Keep this asymmetry fixture-locked.
            dividend_yield_forward: fields
                .dividend_yield
                .and_then(decimal_from_f64)
                .map(|value| value / Decimal::from(100)),
            ex_dividend_date: None,
            fifty_two_week_high: currencies.quote_price(fields.fifty_two_week_high),
            fifty_two_week_low: currencies.quote_price(fields.fifty_two_week_low),
            average_daily_volume_3m: fields.average_daily_volume_3m,
            beta: fields.beta.and_then(decimal_from_f64),
        }
    }

    fn key_statistics_fields(&self) -> V7KeyStatisticsFields {
        V7KeyStatisticsFields {
            market_cap: self
                .market_cap
                .as_ref()
                .copied()
                .map(JsonDecimal::into_decimal),
            shares_outstanding: self
                .shares_outstanding
                .as_ref()
                .copied()
                .map(JsonU64::into_u64),
            eps_trailing_twelve_months: self.eps_trailing_twelve_months.as_ref().copied(),
            trailing_pe: self.trailing_pe.as_ref().copied(),
            dividend_rate: self.dividend_rate.as_ref().copied(),
            trailing_annual_dividend_yield: self.trailing_annual_dividend_yield.as_ref().copied(),
            dividend_yield: self.dividend_yield.as_ref().copied(),
            fifty_two_week_high: self.fifty_two_week_high.as_ref().copied(),
            fifty_two_week_low: self.fifty_two_week_low.as_ref().copied(),
            average_daily_volume_3m: self
                .average_daily_volume_3_month
                .as_ref()
                .copied()
                .map(JsonU64::into_u64),
            beta: self.beta.as_ref().copied(),
        }
    }

    pub(crate) fn calendar_fallback(&self) -> Option<Calendar> {
        let timestamp = self.dividend_date.as_ref().copied()?;
        let date = i64_to_date(timestamp).ok()?;
        Some(Calendar {
            earnings_dates: Vec::new(),
            ex_dividend_date: None,
            dividend_payment_date: Some(date),
        })
    }
}

#[derive(Clone)]
struct QuoteCurrencyUnits {
    quote: Option<ResolvedCurrencyUnit>,
    /// Why the quote currency is unavailable, for the error of callers that require it.
    quote_failure: Option<String>,
    quote_major: Option<ResolvedCurrencyUnit>,
    financial: Option<ResolvedCurrencyUnit>,
}

impl QuoteCurrencyUnits {
    fn from_quote_node(node: &V7QuoteNode) -> Self {
        let (quote, quote_failure) = parse_currency_unit(
            node.currency.as_str(),
            node.currency.invalid_details(),
            "currency",
            false,
        );
        let quote_major = quote.as_ref().map(ResolvedCurrencyUnit::major_unit);
        let financial = if node.financial_currency.invalid_details().is_some() {
            None
        } else {
            node.financial_currency
                .as_str()
                .and_then(nonempty)
                .map_or_else(
                    || quote_major.clone(),
                    ResolvedCurrencyUnit::major_from_code,
                )
        };

        Self {
            quote,
            quote_failure,
            quote_major,
            financial,
        }
    }

    fn from_quote_summary_currency(currency: Option<&str>) -> Self {
        let (quote, quote_failure) = parse_currency_unit(currency, None, "currency", false);
        let quote_major = quote.as_ref().map(ResolvedCurrencyUnit::major_unit);
        let financial = quote_major.clone();

        Self {
            quote,
            quote_failure,
            quote_major,
            financial,
        }
    }

    fn quote_price(&self, value: Option<f64>) -> Option<paft::money::Price> {
        self.quote
            .as_ref()
            .zip(value)
            .and_then(|(unit, value)| unit.price_from_f64(value))
    }

    fn quote_price_amount(&self, value: Option<f64>) -> Option<PriceAmount> {
        self.quote
            .as_ref()
            .zip(value)
            .and_then(|(unit, value)| unit.price_amount_from_f64(value))
    }

    fn quote_money(&self, value: Option<Decimal>) -> Option<paft::money::Money> {
        self.quote_major
            .as_ref()
            .zip(value)
            .and_then(|(unit, value)| unit.money_from_decimal(value).ok())
    }

    fn quote_major_price(&self, value: Option<f64>) -> Option<paft::money::Price> {
        self.quote_major
            .as_ref()
            .zip(value)
            .and_then(|(unit, value)| unit.price_from_f64(value))
    }

    fn financial_price(&self, value: Option<f64>) -> Option<paft::money::Price> {
        self.financial
            .as_ref()
            .zip(value)
            .and_then(|(unit, value)| unit.price_from_f64(value))
    }

    fn quote_currency(&self) -> Result<Currency, &str> {
        self.quote
            .as_ref()
            .map(|unit| unit.currency().clone())
            .ok_or_else(|| {
                self.quote_failure
                    .as_deref()
                    .unwrap_or("the quote has no currency")
            })
    }
}

fn nonempty(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty()).then_some(value)
}

/// Parses a currency code into a unit, with the reason when a present value is unusable.
fn parse_currency_unit(
    code: Option<&str>,
    invalid_details: Option<Cow<'_, str>>,
    field: &'static str,
    major: bool,
) -> (Option<ResolvedCurrencyUnit>, Option<String>) {
    if let Some(details) = invalid_details {
        return (None, Some(format!("invalid field {field}: {details}")));
    }

    let Some(code) = code.and_then(nonempty) else {
        return (None, None);
    };
    let unit = if major {
        ResolvedCurrencyUnit::major_from_code(code)
    } else {
        ResolvedCurrencyUnit::from_code(code)
    };
    unit.map_or_else(
        || (None, Some(format!("invalid currency code {code}"))),
        |unit| (Some(unit), None),
    )
}

#[derive(Deserialize)]
pub struct QuoteSummaryKeyStatistics {
    #[serde(rename = "summaryDetail")]
    summary_detail: Option<SummaryDetailNode>,
    #[serde(rename = "defaultKeyStatistics")]
    default_key_statistics: Option<DefaultKeyStatisticsNode>,
}

#[derive(Default, Deserialize)]
struct SummaryDetailNode {
    #[serde(default)]
    currency: WireValue<String>,
    #[serde(default)]
    beta: WireValue<RawNum<f64>>,
    #[serde(rename = "marketCap")]
    #[serde(default)]
    market_cap: WireValue<RawDecimal>,
    #[serde(rename = "trailingPE")]
    #[serde(default)]
    trailing_pe: WireValue<RawNum<f64>>,
    #[serde(rename = "dividendRate")]
    #[serde(default)]
    dividend_rate: WireValue<RawNum<f64>>,
    #[serde(rename = "dividendYield")]
    #[serde(default)]
    dividend_yield: WireValue<RawNum<f64>>,
    #[serde(rename = "trailingAnnualDividendYield")]
    #[serde(default)]
    trailing_annual_dividend_yield: WireValue<RawNum<f64>>,
    #[serde(rename = "exDividendDate")]
    #[serde(default)]
    ex_dividend_date: WireValue<RawDate>,
    #[serde(rename = "fiftyDayAverage")]
    #[serde(default)]
    fifty_day_average: WireValue<RawNum<f64>>,
    #[serde(rename = "twoHundredDayAverage")]
    #[serde(default)]
    two_hundred_day_average: WireValue<RawNum<f64>>,
    #[serde(rename = "fiftyTwoWeekHigh")]
    #[serde(default)]
    fifty_two_week_high: WireValue<RawNum<f64>>,
    #[serde(rename = "fiftyTwoWeekLow")]
    #[serde(default)]
    fifty_two_week_low: WireValue<RawNum<f64>>,
    #[serde(rename = "averageVolume")]
    #[serde(default)]
    average_volume: WireValue<RawNumU64>,
}

#[derive(Default, Deserialize)]
struct DefaultKeyStatisticsNode {
    #[serde(default)]
    beta: WireValue<RawNum<f64>>,
    #[serde(rename = "sharesOutstanding")]
    #[serde(default)]
    shares_outstanding: WireValue<RawNumU64>,
    #[serde(rename = "trailingEps")]
    #[serde(default)]
    trailing_eps: WireValue<RawNum<f64>>,
}

struct QuoteSummaryKeyStatisticsFields {
    summary_currency: Option<String>,
    beta: Option<f64>,
    fifty_day_average: Option<f64>,
    two_hundred_day_average: Option<f64>,
    market_cap: Option<Decimal>,
    shares_outstanding: Option<u64>,
    trailing_eps: Option<f64>,
    trailing_pe: Option<f64>,
    dividend_rate: Option<f64>,
    trailing_annual_dividend_yield: Option<f64>,
    dividend_yield: Option<f64>,
    ex_dividend_date: Option<i64>,
    fifty_two_week_high: Option<f64>,
    fifty_two_week_low: Option<f64>,
    average_volume: Option<u64>,
}

fn quote_summary_key_statistics_fields(
    summary_detail: &SummaryDetailNode,
    default_key_statistics: &DefaultKeyStatisticsNode,
) -> QuoteSummaryKeyStatisticsFields {
    QuoteSummaryKeyStatisticsFields {
        summary_currency: summary_detail.currency.as_ref().cloned(),
        beta: wire_raw(&summary_detail.beta).or_else(|| wire_raw(&default_key_statistics.beta)),
        fifty_day_average: wire_raw(&summary_detail.fifty_day_average),
        two_hundred_day_average: wire_raw(&summary_detail.two_hundred_day_average),
        market_cap: wire_raw(&summary_detail.market_cap),
        shares_outstanding: wire_raw(&default_key_statistics.shares_outstanding),
        trailing_eps: wire_raw(&default_key_statistics.trailing_eps),
        trailing_pe: wire_raw(&summary_detail.trailing_pe),
        dividend_rate: wire_raw(&summary_detail.dividend_rate),
        trailing_annual_dividend_yield: wire_raw(&summary_detail.trailing_annual_dividend_yield),
        dividend_yield: wire_raw(&summary_detail.dividend_yield),
        ex_dividend_date: wire_raw(&summary_detail.ex_dividend_date),
        fifty_two_week_high: wire_raw(&summary_detail.fifty_two_week_high),
        fifty_two_week_low: wire_raw(&summary_detail.fifty_two_week_low),
        average_volume: wire_raw(&summary_detail.average_volume),
    }
}

impl QuoteSummaryKeyStatistics {
    pub fn into_key_statistics_and_moving_averages(self) -> (KeyStatistics, MovingAverages) {
        let summary_detail = self.summary_detail.unwrap_or_default();
        let default_key_statistics = self.default_key_statistics.unwrap_or_default();
        let fields = quote_summary_key_statistics_fields(&summary_detail, &default_key_statistics);
        let currencies =
            QuoteCurrencyUnits::from_quote_summary_currency(fields.summary_currency.as_deref());
        let moving_averages = MovingAverages {
            fifty_day: currencies.quote_price(fields.fifty_day_average),
            two_hundred_day: currencies.quote_price(fields.two_hundred_day_average),
        };

        let key_statistics = KeyStatistics {
            market_cap: currencies.quote_money(fields.market_cap),
            shares_outstanding: fields.shares_outstanding,
            eps_trailing_twelve_months: currencies.financial_price(fields.trailing_eps),
            pe_trailing_twelve_months: fields.trailing_pe.and_then(decimal_from_f64),
            dividend_per_share_forward: currencies.quote_major_price(fields.dividend_rate),
            dividend_yield_trailing: fields
                .trailing_annual_dividend_yield
                .and_then(decimal_from_f64),
            dividend_yield_forward: fields.dividend_yield.and_then(decimal_from_f64),
            ex_dividend_date: fields.ex_dividend_date.and_then(|ts| i64_to_date(ts).ok()),
            fifty_two_week_high: currencies.quote_price(fields.fifty_two_week_high),
            fifty_two_week_low: currencies.quote_price(fields.fifty_two_week_low),
            average_daily_volume_3m: fields.average_volume,
            beta: fields.beta.and_then(decimal_from_f64),
            as_of: None,
        };

        (key_statistics, moving_averages)
    }

    pub fn into_key_statistics(self) -> KeyStatistics {
        self.into_key_statistics_and_moving_averages().0
    }
}

pub fn quote_summary_key_statistics_from_raw(
    raw: &serde_json::value::RawValue,
) -> Result<QuoteSummaryKeyStatistics, YfError> {
    serde_json::from_str(raw.get()).map_err(YfError::json)
}

pub fn merge_key_statistics(
    mut base: KeyStatistics,
    quote_summary: &KeyStatistics,
) -> KeyStatistics {
    if base.market_cap.is_none() {
        base.market_cap.clone_from(&quote_summary.market_cap);
    }
    if base.shares_outstanding.is_none() {
        base.shares_outstanding = quote_summary.shares_outstanding;
    }
    if base.eps_trailing_twelve_months.is_none() {
        base.eps_trailing_twelve_months
            .clone_from(&quote_summary.eps_trailing_twelve_months);
    }
    if base.pe_trailing_twelve_months.is_none() {
        base.pe_trailing_twelve_months = quote_summary.pe_trailing_twelve_months;
    }
    if base.dividend_per_share_forward.is_none() {
        base.dividend_per_share_forward
            .clone_from(&quote_summary.dividend_per_share_forward);
    }
    if base.dividend_yield_trailing.is_none() {
        base.dividend_yield_trailing = quote_summary.dividend_yield_trailing;
    }
    if base.dividend_yield_forward.is_none() {
        base.dividend_yield_forward = quote_summary.dividend_yield_forward;
    }
    if base.ex_dividend_date.is_none() {
        base.ex_dividend_date = quote_summary.ex_dividend_date;
    }
    if base.fifty_two_week_high.is_none() {
        base.fifty_two_week_high
            .clone_from(&quote_summary.fifty_two_week_high);
    }
    if base.fifty_two_week_low.is_none() {
        base.fifty_two_week_low
            .clone_from(&quote_summary.fifty_two_week_low);
    }
    if base.average_daily_volume_3m.is_none() {
        base.average_daily_volume_3m = quote_summary.average_daily_volume_3m;
    }
    if base.beta.is_none() {
        base.beta = quote_summary.beta;
    }
    base
}

pub fn merge_moving_averages(
    mut base: MovingAverages,
    quote_summary: &MovingAverages,
) -> MovingAverages {
    if base.fifty_day.is_none() {
        base.fifty_day.clone_from(&quote_summary.fifty_day);
    }
    if base.two_hundred_day.is_none() {
        base.two_hundred_day
            .clone_from(&quote_summary.two_hundred_day);
    }
    base
}

pub async fn fetch_quote_summary_key_statistics(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<QuoteSummaryKeyStatistics, YfError> {
    let body = quotesummary::fetch_body(
        client,
        symbol,
        KEY_STATISTICS_MODULES,
        "key_statistics",
        options,
    )
    .await?;

    quotesummary::parse_module_result(&body)
}

/// Centralized function to fetch one or more quotes from the v7 API.
/// It handles caching, retries, and authentication (crumb).
pub async fn fetch_v7_quotes(
    client: &YfClient,
    symbols: &[&str],
    options: &CallOptions,
) -> Result<Vec<V7QuoteNode>, YfError> {
    let values = fetch_v7_quote_values(client, symbols, options).await?;
    Ok(quote_nodes_from_values(client, symbols, values))
}

/// Centralized function to fetch raw quote values from the v7 API.
/// Projection callers can then convert the nodes they need.
pub async fn fetch_v7_quote_values(
    client: &YfClient,
    symbols: &[&str],
    options: &CallOptions,
) -> Result<Vec<Value>, YfError> {
    if symbols.is_empty() {
        return Err(YfError::InvalidParams(
            "symbols list cannot be empty".into(),
        ));
    }

    let normalized_symbols = normalize_symbols(symbols.iter().copied())?;
    let chunks = chunk_v7_quote_symbols(client.base_quote_v7(), normalized_symbols)?;

    let mut chunk_values: Vec<_> = stream::iter(chunks.into_iter().enumerate())
        .map(|(index, symbols)| async move {
            let values = fetch_v7_quote_chunk(client, &symbols, options).await?;
            Ok::<_, YfError>((index, values))
        })
        .buffer_unordered(MAX_V7_QUOTE_CONCURRENT_REQUESTS)
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .collect::<Result<_, _>>()?;

    chunk_values.sort_unstable_by_key(|(index, _)| *index);
    let total_len = chunk_values.iter().map(|(_, values)| values.len()).sum();
    let mut values = Vec::with_capacity(total_len);
    for (_, mut chunk) in chunk_values {
        values.append(&mut chunk);
    }

    Ok(values)
}

fn chunk_v7_quote_symbols(
    base_url: &Url,
    normalized_symbols: Vec<String>,
) -> Result<Vec<Vec<String>>, YfError> {
    let mut chunks = Vec::new();
    let mut current = Vec::new();

    for symbol in normalized_symbols {
        let mut candidate = current.clone();
        candidate.push(symbol.clone());

        if candidate.len() > MAX_V7_QUOTE_SYMBOLS_PER_REQUEST
            || v7_quote_url(&candidate, base_url).as_str().len() > MAX_V7_QUOTE_URL_BYTES
        {
            if current.is_empty() {
                return Err(YfError::InvalidParams(format!(
                    "symbol {symbol:?} makes v7 quote URL exceed {MAX_V7_QUOTE_URL_BYTES} bytes"
                )));
            }

            chunks.push(std::mem::take(&mut current));
            current.push(symbol);
        } else {
            current = candidate;
        }
    }

    if !current.is_empty() {
        chunks.push(current);
    }

    Ok(chunks)
}

async fn fetch_v7_quote_chunk(
    client: &YfClient,
    normalized_symbols: &[String],
    options: &CallOptions,
) -> Result<Vec<Value>, YfError> {
    let url = v7_quote_url(normalized_symbols, client.base_quote_v7());
    let fixture_key = normalized_symbols.join("-");

    let (body_to_parse, _) = net::fetch_text_with_auth_retry(
        client,
        url,
        net::AuthFetchConfig {
            auth_mode: net::AuthMode::OptionalCrumb,
            cache_endpoint: CacheEndpoint::Quote,
            options,
            cache_body: None,
            endpoint: "quote_v7",
            fixture_key: &fixture_key,
            ext: "json",
            retry_on_invalid_crumb_body: true,
            cache_validator: Some(validate_v7_quote_body),
        },
        |url| client.http().get(url).header("accept", "application/json"),
    )
    .await?;

    let env: V7Envelope = serde_json::from_str(&body_to_parse).map_err(YfError::json)?;
    let quote_response = env
        .quote_response
        .ok_or_else(|| YfError::MissingData("v7 quoteResponse missing".into()))?;
    reject_v7_quote_error(&quote_response)?;

    let nodes = quote_response
        .result
        .ok_or_else(|| YfError::MissingData("v7 quoteResponse.result missing".into()))?;

    Ok(nodes)
}

fn v7_quote_url(normalized_symbols: &[String], base_url: &Url) -> Url {
    let mut url = base_url.clone();
    url.query_pairs_mut()
        .append_pair("symbols", &normalized_symbols.join(","));
    url
}

fn validate_v7_quote_body(body: &str) -> Result<(), YfError> {
    let env: V7Envelope = serde_json::from_str(body).map_err(YfError::json)?;
    let quote_response = env
        .quote_response
        .ok_or_else(|| YfError::MissingData("v7 quoteResponse missing".into()))?;
    reject_v7_quote_error(&quote_response)
}

fn reject_v7_quote_error(quote_response: &V7QuoteResponse) -> Result<(), YfError> {
    if let Some(error) = quote_response.error.as_ref() {
        crate::core::logging::trace_error!(
            description = %error.description,
            "quoteResponse error"
        );
        return Err(YfError::Api(format!("yahoo error: {}", error.description)));
    }

    Ok(())
}

pub fn quote_nodes_from_values(
    client: &YfClient,
    requested_symbols: &[&str],
    values: Vec<Value>,
) -> Vec<V7QuoteNode> {
    let nodes: Vec<V7QuoteNode> = values
        .into_iter()
        .filter_map(|value| serde_json::from_value(value).ok())
        .collect();
    store_v7_quote_side_effects(client, requested_symbols, &nodes);
    nodes
}

pub fn first_quote_node_from_nodes(nodes: Vec<V7QuoteNode>) -> Option<V7QuoteNode> {
    nodes.into_iter().next()
}

pub fn required_quote_node_from_nodes(
    nodes: Vec<V7QuoteNode>,
    symbol: &str,
) -> Result<V7QuoteNode, YfError> {
    first_quote_node_from_nodes(nodes).ok_or_else(|| {
        YfError::MissingData(format!("no valid quote result found for symbol {symbol}"))
    })
}

fn store_v7_quote_side_effects(
    client: &YfClient,
    requested_symbols: &[&str],
    nodes: &[V7QuoteNode],
) {
    let mut resolved_requests = vec![false; requested_symbols.len()];

    for node in nodes {
        let provider_symbol = nonempty_symbol(node.symbol.as_str());
        if let Some(symbol) = provider_symbol {
            store_quote_node_hints(client, symbol, node);
            store_requested_alias_hints(client, requested_symbols, symbol, node);
            store_quote_node_instrument(client, symbol, node);
        }

        mark_resolved_requested_symbol(requested_symbols, &mut resolved_requests, provider_symbol);

        if requested_symbols.len() == 1
            && provider_symbol.is_none_or(|symbol| !same_symbol(symbol, requested_symbols[0]))
        {
            store_quote_node_hints(client, requested_symbols[0], node);
        }
    }

    for (symbol, resolved) in requested_symbols.iter().zip(resolved_requests) {
        if !resolved {
            client.store_currency_hints(
                symbol,
                CurrencyHints::from_quote(None, None, None, None, None),
            );
        }
    }
}

fn store_quote_node_hints(client: &YfClient, symbol: &str, node: &V7QuoteNode) {
    client.store_currency_hints(
        symbol,
        CurrencyHints::from_quote(
            node.currency.as_str(),
            node.financial_currency.as_str(),
            node.exchange.as_str(),
            node.full_exchange_name.as_str(),
            node.quote_type.as_str(),
        ),
    );
}

fn store_quote_node_instrument(client: &YfClient, symbol: &str, node: &V7QuoteNode) {
    let exch = node.exchange();
    let Some(kind) = node
        .quote_type
        .as_str()
        .and_then(|s| parse_yahoo_quote_type(s).ok())
    else {
        return;
    };

    let inst = match exch {
        Some(ex) => Instrument::from_symbol_and_exchange(symbol, ex, kind),
        None => Instrument::from_symbol(symbol, kind),
    };
    if let Ok(inst) = inst {
        client.store_instrument(symbol.to_string(), inst);
    }
}

fn store_requested_alias_hints(
    client: &YfClient,
    requested_symbols: &[&str],
    provider_symbol: &str,
    node: &V7QuoteNode,
) {
    for requested in requested_symbols {
        if same_symbol(provider_symbol, requested) && !same_cache_key(provider_symbol, requested) {
            store_quote_node_hints(client, requested, node);
        }
    }
}

fn mark_resolved_requested_symbol(
    requested_symbols: &[&str],
    resolved: &mut [bool],
    provider_symbol: Option<&str>,
) {
    if let Some(symbol) = provider_symbol {
        for (idx, requested) in requested_symbols.iter().enumerate() {
            if same_symbol(symbol, requested) {
                resolved[idx] = true;
            }
        }
    }

    if requested_symbols.len() == 1
        && provider_symbol.is_none_or(|symbol| !same_symbol(symbol, requested_symbols[0]))
    {
        resolved[0] = true;
    }
}

fn nonempty_symbol(symbol: Option<&str>) -> Option<&str> {
    symbol.map(str::trim).filter(|symbol| !symbol.is_empty())
}

fn same_symbol(left: &str, right: &str) -> bool {
    left.trim().eq_ignore_ascii_case(right.trim())
}

fn same_cache_key(left: &str, right: &str) -> bool {
    left.trim() == right.trim()
}

impl TryFrom<V7QuoteNode> for Quote {
    type Error = YfError;

    fn try_from(n: V7QuoteNode) -> Result<Self, Self::Error> {
        n.to_quote()
    }
}

impl V7QuoteNode {
    /// The quote, or `None` when its instrument or currency is unusable.
    pub(crate) fn to_quote_item(&self) -> Option<Quote> {
        let instrument = self.instrument(self.exchange()).ok()?;
        let currency = self.currency_units().quote_currency().ok()?;
        Some(self.quote_from_instrument(instrument, currency))
    }

    pub(crate) fn to_quote(&self) -> Result<Quote, YfError> {
        let instrument = self.instrument(self.exchange())?;
        let currency = self
            .currency_units()
            .quote_currency()
            .map_err(|issue| YfError::InvalidData(format!("invalid quote currency: {issue}")))?;

        Ok(self.quote_from_instrument(instrument, currency))
    }

    fn quote_from_instrument(&self, instrument: Instrument, currency: Currency) -> Quote {
        let currencies = self.currency_units();
        let name = self
            .long_name
            .as_ref()
            .or(self.short_name.as_ref())
            .cloned();
        let bid_size = self.bid_size.as_ref().copied().map(JsonU64::into_u64);
        let ask_size = self.ask_size.as_ref().copied().map(JsonU64::into_u64);

        Quote {
            instrument,
            name,
            currency,
            price: currencies.quote_price_amount(self.regular_market_price.as_ref().copied()),
            bid: Self::positive_book_level(self.bid.as_ref().copied(), bid_size, &currencies),
            ask: Self::positive_book_level(self.ask.as_ref().copied(), ask_size, &currencies),
            previous_close: currencies
                .quote_price_amount(self.regular_market_previous_close.as_ref().copied()),
            day_volume: self
                .regular_market_volume
                .as_ref()
                .copied()
                .map(JsonU64::into_u64)
                .and_then(quantity_from_u64),
            market_state: self.market_state(),
            as_of: self.as_of(),
            provider: (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_base_url() -> Url {
        Url::parse("https://query1.finance.yahoo.com/v7/finance/quote").unwrap()
    }

    #[test]
    fn quote_symbol_chunks_respect_max_symbol_count() {
        let symbols = (0..=MAX_V7_QUOTE_SYMBOLS_PER_REQUEST)
            .map(|idx| format!("SYM{idx}"))
            .collect::<Vec<_>>();

        let chunks = chunk_v7_quote_symbols(&test_base_url(), symbols).unwrap();

        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].len(), MAX_V7_QUOTE_SYMBOLS_PER_REQUEST);
        assert_eq!(chunks[1].len(), 1);
    }

    #[test]
    fn quote_symbol_chunks_respect_encoded_url_byte_limit() {
        let symbols = (0..40)
            .map(|idx| format!("SYM{idx:03}{}", "X".repeat(70)))
            .collect::<Vec<_>>();

        let chunks = chunk_v7_quote_symbols(&test_base_url(), symbols).unwrap();

        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|chunk| {
            v7_quote_url(chunk, &test_base_url()).as_str().len() <= MAX_V7_QUOTE_URL_BYTES
        }));
    }
}
