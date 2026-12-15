use serde::Deserialize;
use serde_json::Value;
use url::Url;

use crate::{
    YfClient, YfError,
    core::{
        CallOptions,
        client::{CacheEndpoint, SymbolEndpoint, normalize_symbol},
        conversions::decimal_from_f64,
        currency_resolver::{
            CurrencyHints, ResolvedCurrency, ResolvedCurrencyUnit, TradingCurrencyEvidence,
        },
        net,
        wire::{JsonU64, WireValue},
        yahoo_vocab::{first_parsed_yahoo_exchange, parse_yahoo_quote_type},
    },
};

use super::model::{OptionChain, OptionContract};
use chrono::{TimeZone, Utc};
use paft::NonNegativeDecimal;
use paft::domain::{AssetKind, Instrument};
use paft::market::options::{OptionContractKey, OptionSide};

/* ---------------- Public: expirations + chain ---------------- */

pub async fn expiration_dates(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Vec<i64>, YfError> {
    let symbol = normalize_symbol(symbol)?;
    let (body, _used_url) = fetch_options_raw(client, &symbol, None, options).await?;
    let env: OptEnvelope = serde_json::from_str(&body).map_err(YfError::json)?;

    let first = first_option_result(env)?;

    Ok(first.expiration_dates.unwrap_or_default())
}

pub async fn option_chain(
    client: &YfClient,
    symbol: &str,
    date: Option<i64>,
    options: &CallOptions,
) -> Result<OptionChain, YfError> {
    let symbol = normalize_symbol(symbol)?;
    let (body, used_url) = fetch_options_raw(client, &symbol, date, options).await?;
    let env: OptEnvelope = serde_json::from_str(&body).map_err(YfError::json)?;

    let first = first_option_result(env)?;

    if let Some(quote) = first.quote.as_ref() {
        client.store_currency_hints(
            &symbol,
            CurrencyHints::from_options_quote(
                quote.currency.as_str(),
                quote.exchange.as_str(),
                quote.full_exchange_name.as_str(),
                quote.quote_type.as_str(),
            ),
        );
    }

    let currency_from_response = currency_from_result(&first);
    let underlying_from_response = underlying_instrument_from_result(&first);
    let raw_underlying_quote_type = quote_type_from_result(&first);

    let Some(od) = first.options.and_then(|mut v| v.pop()) else {
        return Ok(empty_chain());
    };

    let expiration = od.expiration_date.as_ref().copied().or_else(|| {
        used_url.query().and_then(|q| {
            q.split('&')
                .find_map(|kv| kv.strip_prefix("date=").and_then(|v| v.parse::<i64>().ok()))
        })
    });

    if !option_date_has_contracts(&od) {
        return Ok(empty_chain());
    }

    let currency = client
        .resolve_trading_currency(
            &symbol,
            None,
            TradingCurrencyEvidence::OptionsQuote(currency_from_response.as_deref()),
            options,
        )
        .await
        .ok()
        .map(ResolvedCurrency::into_unit);
    let underlying = underlying_instrument(
        client,
        &symbol,
        underlying_from_response,
        raw_underlying_quote_type,
    )?;
    let projection = OptionProjectionContext {
        expiration,
        currency: currency.as_ref(),
        underlying: &underlying,
    };

    let mut contracts = Vec::new();
    project_option_side(od.calls, OptionSide::Call, projection, &mut contracts);
    project_option_side(od.puts, OptionSide::Put, projection, &mut contracts);

    Ok(OptionChain {
        contracts,
        provider: (),
    })
}

const fn empty_chain() -> OptionChain {
    OptionChain {
        contracts: Vec::new(),
        provider: (),
    }
}

fn underlying_instrument(
    client: &YfClient,
    symbol: &str,
    response_instrument: Option<Instrument>,
    raw_quote_type: Option<String>,
) -> Result<Instrument, YfError> {
    if let Some(instrument) = response_instrument {
        client.store_instrument(symbol.to_string(), instrument.clone());
        client.store_instrument(instrument.symbol.as_str().to_string(), instrument.clone());
        return Ok(instrument);
    }

    if let Some(instrument) = client.cached_instrument(symbol) {
        return Ok(instrument);
    }

    Err(YfError::OptionUnderlyingTypeUnavailable {
        symbol: symbol.to_string(),
        quote_type: raw_quote_type,
    })
}

#[derive(Clone, Copy)]
struct OptionProjectionContext<'a> {
    expiration: Option<i64>,
    currency: Option<&'a ResolvedCurrencyUnit>,
    underlying: &'a Instrument,
}

fn project_option_side(
    side: Option<Vec<Value>>,
    option_side: OptionSide,
    projection: OptionProjectionContext<'_>,
    out: &mut Vec<OptionContract>,
) {
    out.extend(side.unwrap_or_default().into_iter().filter_map(|contract| {
        let contract = OptContractNode::deserialize(&contract).ok()?;
        project_option_contract(&contract, option_side, projection)
    }));
}

fn project_option_contract(
    contract: &OptContractNode,
    option_side: OptionSide,
    projection: OptionProjectionContext<'_>,
) -> Option<OptionContract> {
    let exp_ts = contract
        .expiration
        .as_ref()
        .copied()
        .or(projection.expiration)?;
    let exp_dt = Utc.timestamp_opt(exp_ts, 0).single()?;
    let strike_raw = contract.strike.as_ref().copied()?;
    let currency = projection.currency?;
    let strike = currency.price_from_f64(strike_raw)?;

    let mut key = OptionContractKey::new(
        projection.underlying.clone(),
        option_side,
        strike,
        exp_dt.date_naive(),
    );
    if let Some(contract_instrument) = contract
        .contract_symbol
        .as_ref()
        .and_then(|symbol| Instrument::from_symbol(symbol, AssetKind::Option).ok())
    {
        key = key.with_contract_instrument(contract_instrument);
    }
    let option_price = |value: &WireValue<f64>| {
        value
            .as_ref()
            .copied()
            .and_then(|value| currency.price_amount_from_f64(value))
    };

    Some(OptionContract {
        key,
        currency: currency.currency().clone(),
        price: option_price(&contract.last_price),
        bid: option_price(&contract.bid),
        ask: option_price(&contract.ask),
        volume: contract.volume.as_ref().copied().map(JsonU64::into_u64),
        open_interest: contract
            .open_interest
            .as_ref()
            .copied()
            .map(JsonU64::into_u64),
        implied_volatility: contract
            .implied_volatility
            .as_ref()
            .copied()
            .and_then(decimal_from_f64)
            .and_then(|decimal| NonNegativeDecimal::new(decimal).ok()),
        in_the_money: contract.in_the_money.as_ref().copied(),
        expiration_at: Some(exp_dt),
        last_trade_at: contract
            .last_trade_date
            .as_ref()
            .copied()
            .and_then(|value| Utc.timestamp_opt(value, 0).single()),
        greeks: None,
        provider: (),
    })
}

fn underlying_instrument_from_result(node: &OptResultNode) -> Option<Instrument> {
    let quote = node.quote.as_ref();
    let symbol = node
        .underlying_symbol
        .as_ref()
        .map(String::as_str)
        .or_else(|| quote.and_then(|quote| quote.symbol.as_str()))?;
    let kind = quote
        .and_then(|quote| quote.quote_type.as_str())
        .and_then(|value| quote_type_to_asset_kind(value).ok())?;
    let exchange = quote.and_then(OptQuoteNode::exchange);

    match exchange {
        Some(exchange) => Instrument::from_symbol_and_exchange(symbol, exchange, kind),
        None => Instrument::from_symbol(symbol, kind),
    }
    .ok()
}

fn quote_type_to_asset_kind(value: &str) -> Result<AssetKind, YfError> {
    parse_yahoo_quote_type(value)
}

fn quote_type_from_result(node: &OptResultNode) -> Option<String> {
    node.quote
        .as_ref()
        .and_then(|quote| quote.quote_type.as_str())
        .map(str::trim)
        .filter(|quote_type| !quote_type.is_empty())
        .map(str::to_string)
}

fn option_date_has_contracts(node: &OptByDateNode) -> bool {
    node.calls.as_ref().is_some_and(|calls| !calls.is_empty())
        || node.puts.as_ref().is_some_and(|puts| !puts.is_empty())
}

/* ---------------- Internal: raw fetch with auth fallback ---------------- */

async fn fetch_options_raw(
    client: &YfClient,
    symbol: &str,
    date: Option<i64>,
    options: &CallOptions,
) -> Result<(String, Url), YfError> {
    let symbol = normalize_symbol(symbol)?;
    let mut url = client.symbol_url(SymbolEndpoint::OptionsV7, &symbol)?;
    {
        let mut qp = url.query_pairs_mut();
        if let Some(d) = date {
            qp.append_pair("date", &d.to_string());
        }
    }

    let fixture_key = date.map_or_else(|| symbol.clone(), |d| format!("{symbol}_{d}"));
    net::fetch_text_with_auth_retry(
        client,
        url,
        net::AuthFetchConfig {
            auth_mode: net::AuthMode::OptionalCrumb,
            cache_endpoint: CacheEndpoint::Options,
            options,
            cache_body: None,
            endpoint: "options_v7",
            fixture_key: &fixture_key,
            ext: "json",
            retry_on_invalid_crumb_body: true,
            cache_validator: Some(validate_options_body),
        },
        |url| client.http().get(url).header("accept", "application/json"),
    )
    .await
}

/* ---------------- Minimal serde mapping for v7 options ---------------- */

#[derive(Deserialize)]
struct OptEnvelope {
    #[serde(rename = "optionChain")]
    option_chain: Option<OptChainNode>,
}

#[derive(Deserialize)]
struct OptChainNode {
    result: Option<Vec<OptResultNode>>,
    error: Option<serde_json::Value>,
}

fn validate_options_body(body: &str) -> Result<(), YfError> {
    let env: OptEnvelope = serde_json::from_str(body).map_err(YfError::json)?;
    first_option_result(env).map(|_| ())
}

#[derive(Deserialize)]
struct OptResultNode {
    #[serde(rename = "underlyingSymbol")]
    #[serde(default)]
    underlying_symbol: WireValue<String>,
    #[serde(rename = "expirationDates")]
    expiration_dates: Option<Vec<i64>>,
    quote: Option<OptQuoteNode>,
    options: Option<Vec<OptByDateNode>>,
}

fn first_option_result(env: OptEnvelope) -> Result<OptResultNode, YfError> {
    let option_chain = env
        .option_chain
        .ok_or_else(|| YfError::MissingData("empty options result".into()))?;

    if let Some(error) = option_chain.error.as_ref() {
        let message = option_chain_error_message(error);
        crate::core::logging::trace_error!(
            error = %message,
            "optionChain error"
        );
        return Err(YfError::Api(format!("yahoo error: {message}")));
    }

    option_chain
        .result
        .and_then(|mut v| v.pop())
        .ok_or_else(|| YfError::MissingData("empty options result".into()))
}

fn option_chain_error_message(error: &Value) -> String {
    error
        .get("description")
        .and_then(Value::as_str)
        .or_else(|| error.get("message").and_then(Value::as_str))
        .map_or_else(|| error.to_string(), str::to_owned)
}

#[derive(Deserialize)]
struct OptQuoteNode {
    #[serde(default)]
    symbol: WireValue<String>,
    #[serde(rename = "quoteType")]
    #[serde(default)]
    quote_type: WireValue<String>,
    #[serde(rename = "fullExchangeName")]
    #[serde(default)]
    full_exchange_name: WireValue<String>,
    #[serde(default)]
    exchange: WireValue<String>,
    #[serde(default)]
    market: WireValue<String>,
    #[serde(rename = "marketCapFigureExchange")]
    #[serde(default)]
    market_cap_figure_exchange: WireValue<String>,
    #[serde(default)]
    currency: WireValue<String>,
}

impl OptQuoteNode {
    fn exchange(&self) -> Option<paft::domain::Exchange> {
        first_parsed_yahoo_exchange([
            self.full_exchange_name.as_str(),
            self.exchange.as_str(),
            self.market.as_str(),
            self.market_cap_figure_exchange.as_str(),
        ])
    }
}

#[derive(Deserialize)]
struct OptByDateNode {
    #[serde(rename = "expirationDate")]
    #[serde(default)]
    expiration_date: WireValue<i64>,
    calls: Option<Vec<Value>>,
    puts: Option<Vec<Value>>,
}

#[derive(Deserialize)]
struct OptContractNode {
    #[serde(rename = "contractSymbol")]
    #[serde(default)]
    contract_symbol: WireValue<String>,
    #[serde(rename = "expiration")]
    #[serde(default)]
    expiration: WireValue<i64>,
    #[serde(rename = "lastTradeDate")]
    #[serde(default)]
    last_trade_date: WireValue<i64>,
    #[serde(default)]
    strike: WireValue<f64>,
    #[serde(rename = "lastPrice")]
    #[serde(default)]
    last_price: WireValue<f64>,
    #[serde(default)]
    bid: WireValue<f64>,
    #[serde(default)]
    ask: WireValue<f64>,
    #[serde(default)]
    volume: WireValue<JsonU64>,
    #[serde(rename = "openInterest")]
    #[serde(default)]
    open_interest: WireValue<JsonU64>,
    #[serde(rename = "impliedVolatility")]
    #[serde(default)]
    implied_volatility: WireValue<f64>,
    #[serde(rename = "inTheMoney")]
    #[serde(default)]
    in_the_money: WireValue<bool>,
}

fn currency_from_result(node: &OptResultNode) -> Option<String> {
    node.quote
        .as_ref()
        .and_then(|q| q.currency.as_ref().cloned())
}
