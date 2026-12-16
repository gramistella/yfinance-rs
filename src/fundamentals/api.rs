use chrono::{DateTime, Duration, NaiveDate, Utc};
use std::collections::BTreeMap;

use crate::{
    core::{
        CallOptions, YfClient, YfError,
        client::{CacheEndpoint, SymbolEndpoint, normalize_symbol},
        conversions::{i64_to_date, i64_to_datetime, string_to_period},
        currency_resolver::{
            CurrencyHints, ReportingCurrencyEvidence, ResolvedCurrency, ResolvedCurrencyUnit,
        },
        projection::{WireRaw, nonempty, wire_raw},
        wire::{BorrowedWireValue, RawDate, RawDecimal, RawNumU64, WireField, WireValue},
    },
    fundamentals::wire::{TimeseriesData, TimeseriesEnvelope},
};
use paft::domain::ReportingPeriod;
use paft::fundamentals::profile::ShareCount;
use paft::fundamentals::{LineItem, OptionLineItemExt};
use paft::money::{Currency, Money, Price, QuantityAmount};
use url::Url;

use super::fetch::{fetch_modules_body, parse_modules};
use super::timeseries_types::{TimeseriesType, balance, cashflow, income};
use super::{
    BalanceSheetRow, CashflowRow, Earnings, EarningsQuarter, EarningsQuarterEps, EarningsYear,
    FinancialStatementRows, IncomeStatementRow, MaturitySchedule, StatementPeriod,
};

const SECONDS_PER_DAY: i64 = 24 * 60 * 60;
const STATEMENT_LOOKBACK_DAYS: i64 = 365 * 5;
// Matches Python yfinance's get_shares_full(start=None, end=None) default.
const SHARE_COUNT_LOOKBACK_DAYS: i64 = 548;

/// The module's node, or `None` when Yahoo sent no usable module.
fn module_ref<T>(value: &impl WireField<T>) -> Option<&T> {
    value.as_ref()
}

fn period_from_wire(value: &WireValue<String>) -> Option<ReportingPeriod> {
    string_to_period(nonempty(value.as_ref().map(String::as_str))?).ok()
}

/// The money amount of `value` in `unit`, or `None` when there is no value or no unit.
fn money_in(unit: Option<&ResolvedCurrencyUnit>, value: Option<paft::Decimal>) -> Option<Money> {
    unit?.money_from_decimal(value?).ok()
}

fn price_in_from_decimal(
    unit: Option<&ResolvedCurrencyUnit>,
    value: Option<paft::Decimal>,
) -> Option<Price> {
    unit?.price_from_decimal(value?)
}

fn price_in_from_f64(unit: Option<&ResolvedCurrencyUnit>, value: Option<f64>) -> Option<Price> {
    unit?.price_from_f64(value?)
}

/// One observation of a statement timeseries.
#[derive(serde::Deserialize)]
#[serde(bound(deserialize = "WireValue<T>: serde::Deserialize<'de>"))]
struct TimeseriesObservation<'a, T> {
    #[serde(rename = "asOfDate")]
    as_of_date: Option<&'a str>,
    #[serde(rename = "currencyCode")]
    currency_code: Option<&'a str>,
    #[serde(rename = "restatedValue")]
    #[serde(default)]
    restated_value: WireValue<T>,
    #[serde(rename = "reportedValue")]
    #[serde(default)]
    reported_value: WireValue<T>,
}

impl<T: Copy + WireRaw> TimeseriesObservation<'_, T> {
    /// The observation's value: `restatedValue`, as Yahoo's own page shows it, or
    /// `reportedValue` when the restated value is absent or null. Old types send only
    /// `reportedValue`. Zero is a value, and a missing value stays missing.
    fn value(&self) -> Option<T::Raw> {
        if let Some(value) = wire_raw(&self.restated_value) {
            return Some(value);
        }
        if self.restated_value.invalid_details().is_some() {
            return None;
        }
        wire_raw(&self.reported_value)
    }
}

struct TimeseriesRequest<'a> {
    client: &'a YfClient,
    symbol: &'a str,
    period: StatementPeriod,
    override_currency: Option<Currency>,
    options: &'a CallOptions,
    types: &'a [TimeseriesType],
    monetary_types: &'a [TimeseriesType],
}

/// One series of the response, with what a statement needs to read its values.
#[derive(Clone, Copy)]
struct TimeseriesSeries<'a> {
    series: TimeseriesType,
    values_json: &'a serde_json::value::RawValue,
    currency: Option<&'a ResolvedCurrencyUnit>,
    ignore_value_currency_codes: bool,
}

impl<'a> TimeseriesSeries<'a> {
    /// The series as an item that fills `rows_map`.
    fn item<T>(self, rows_map: &'a mut BTreeMap<NaiveDate, T>) -> TimeseriesItem<'a, T> {
        TimeseriesItem {
            series: self.series,
            values_json: self.values_json,
            rows_map,
            currency: self.currency,
            ignore_value_currency_codes: self.ignore_value_currency_codes,
        }
    }
}

struct TimeseriesItem<'a, T> {
    series: TimeseriesType,
    values_json: &'a serde_json::value::RawValue,
    rows_map: &'a mut BTreeMap<NaiveDate, T>,
    currency: Option<&'a ResolvedCurrencyUnit>,
    ignore_value_currency_codes: bool,
}

/// Requests `types` once and calls `process_series` for each requested series in the response.
async fn fetch_timeseries_data<F>(
    request: TimeseriesRequest<'_>,
    mut process_series: F,
) -> Result<(), YfError>
where
    F: for<'a> FnMut(TimeseriesSeries<'a>),
{
    let TimeseriesRequest {
        client,
        symbol,
        period,
        override_currency,
        options,
        types,
        monetary_types,
    } = request;
    let symbol = normalize_symbol(symbol)?;

    let has_currency_override = override_currency.is_some();
    let type_names: Vec<(TimeseriesType, String)> = types
        .iter()
        .map(|series| (*series, series.name(period)))
        .collect();
    let monetary_names: Vec<String> = monetary_types
        .iter()
        .map(|series| series.name(period))
        .collect();
    let url = timeseries_url(client, &symbol, &type_names)?;
    let body = fetch_timeseries_body(
        client,
        &symbol,
        "financial_statements",
        period.prefix(),
        url,
        options,
    )
    .await?;

    let envelope: TimeseriesEnvelope<'_> = serde_json::from_str(&body).map_err(YfError::json)?;
    let result_vec = timeseries_results(envelope)?;

    if result_vec.is_empty() {
        return Ok(());
    }

    let (direct_currency, needs_currency) =
        timeseries_currency_evidence(&result_vec, &monetary_names);
    let currency = if needs_currency {
        client
            .resolve_reporting_currency(
                &symbol,
                override_currency,
                ReportingCurrencyEvidence::TimeseriesCurrencyCode(direct_currency.as_deref()),
                options,
            )
            .await
            .ok()
            .map(ResolvedCurrency::into_unit)
    } else {
        None
    };

    for item in result_vec {
        if item_is_empty_metadata(&item) {
            continue;
        }
        if item.values.is_empty() {
            continue;
        }

        for (key, values_json) in item.values {
            let Some((series, _)) = type_names.iter().find(|(_, name)| *name == key) else {
                continue;
            };
            process_series(TimeseriesSeries {
                series: *series,
                values_json,
                currency: currency.as_ref(),
                ignore_value_currency_codes: has_currency_override,
            });
        }
    }

    Ok(())
}

fn item_is_empty_metadata(item: &TimeseriesData<'_>) -> bool {
    item.meta.is_some() && item.timestamp.is_none() && item.values.is_empty()
}

async fn fetch_timeseries_body(
    client: &YfClient,
    symbol: &str,
    endpoint_name: &'static str,
    prefix: &str,
    url: Url,
    options: &CallOptions,
) -> Result<String, YfError> {
    let endpoint = format!("timeseries_{endpoint_name}_{prefix}");
    let (body, _) = crate::core::net::fetch_text_with_auth_retry(
        client,
        url,
        crate::core::net::AuthFetchConfig {
            auth_mode: crate::core::net::AuthMode::RequiredCrumb,
            cache_endpoint: CacheEndpoint::Fundamentals,
            options,
            cache_body: None,
            endpoint: &endpoint,
            fixture_key: symbol,
            ext: "json",
            retry_on_invalid_crumb_body: true,
            cache_validator: Some(validate_timeseries_body),
        },
        |url| client.http().get(url),
    )
    .await?;

    Ok(body)
}

fn validate_timeseries_body(body: &str) -> Result<(), YfError> {
    let envelope: TimeseriesEnvelope<'_> = serde_json::from_str(body).map_err(YfError::json)?;
    timeseries_results(envelope).map(|_| ())
}

fn timeseries_results(
    envelope: TimeseriesEnvelope<'_>,
) -> Result<Vec<TimeseriesData<'_>>, YfError> {
    reject_timeseries_error(&envelope)?;

    envelope
        .timeseries
        .and_then(|ts| ts.result)
        .ok_or_else(|| YfError::MissingData("missing timeseries result".into()))
}

fn reject_timeseries_error(envelope: &TimeseriesEnvelope<'_>) -> Result<(), YfError> {
    if let Some(error) = envelope
        .timeseries
        .as_ref()
        .and_then(|ts| ts.error.as_ref())
        .or_else(|| {
            envelope
                .finance
                .as_ref()
                .and_then(|finance| finance.error.as_ref())
        })
    {
        let message = timeseries_error_message(error);
        crate::core::logging::trace_error!(
            error = %message,
            "timeseries error"
        );
        return Err(YfError::Api(format!("yahoo error: {message}")));
    }

    Ok(())
}

#[derive(serde::Deserialize)]
struct TimeseriesErrorText<'a> {
    description: Option<&'a str>,
    message: Option<&'a str>,
    code: Option<&'a str>,
}

fn timeseries_error_message(error: &serde_json::value::RawValue) -> String {
    serde_json::from_str::<TimeseriesErrorText<'_>>(error.get())
        .ok()
        .and_then(|error| {
            [error.description, error.message, error.code]
                .into_iter()
                .flatten()
                .map(str::trim)
                .find(|value| !value.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| error.get().to_owned())
}

fn timeseries_url(
    client: &YfClient,
    symbol: &str,
    type_names: &[(TimeseriesType, String)],
) -> Result<Url, YfError> {
    let type_str = type_names
        .iter()
        .map(|(_, name)| name.as_str())
        .collect::<Vec<_>>()
        .join(",");
    let (start_ts, end_ts) = timeseries_window();

    let symbol = normalize_symbol(symbol)?;
    let mut url = client.symbol_url(SymbolEndpoint::Timeseries, &symbol)?;
    url.query_pairs_mut()
        .append_pair("symbol", &symbol)
        .append_pair("type", &type_str)
        .append_pair("period1", &start_ts.to_string())
        .append_pair("period2", &end_ts.to_string());

    Ok(url)
}

fn timeseries_window() -> (i64, i64) {
    window_ending_at_next_utc_midnight(Utc::now(), STATEMENT_LOOKBACK_DAYS)
}

fn shares_window(
    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,
) -> Result<(i64, i64), YfError> {
    let end_ts = end.map_or_else(
        || next_utc_midnight_timestamp(Utc::now()),
        |dt| dt.timestamp(),
    );
    let start_ts = start.map_or_else(
        || timestamp_days_before(end_ts, SHARE_COUNT_LOOKBACK_DAYS),
        |dt| dt.timestamp(),
    );

    if start_ts >= end_ts {
        return Err(YfError::InvalidDates);
    }

    Ok((start_ts, end_ts))
}

fn window_ending_at_next_utc_midnight(now: DateTime<Utc>, lookback_days: i64) -> (i64, i64) {
    let end_ts = next_utc_midnight_timestamp(now);
    let start_ts = timestamp_days_before(end_ts, lookback_days);

    (start_ts, end_ts)
}

const fn next_utc_midnight_timestamp(now: DateTime<Utc>) -> i64 {
    (now.timestamp().div_euclid(SECONDS_PER_DAY) + 1) * SECONDS_PER_DAY
}

fn timestamp_days_before(end_ts: i64, lookback_days: i64) -> i64 {
    DateTime::from_timestamp(end_ts, 0)
        .and_then(|end| end.checked_sub_signed(Duration::days(lookback_days)))
        .map_or(0, |start| start.timestamp())
}

fn timeseries_currency_evidence(
    result: &[TimeseriesData<'_>],
    monetary_names: &[String],
) -> (Option<String>, bool) {
    let mut currency_code: Option<String> = None;
    let mut invalid_currency_code: Option<String> = None;
    let mut needs_currency = false;

    for item in result {
        for (key, values_json) in &item.values {
            if !monetary_names.contains(key) {
                continue;
            }

            let Ok(values) =
                serde_json::from_str::<Vec<&serde_json::value::RawValue>>(values_json.get())
            else {
                continue;
            };

            for value in values {
                let Ok(value) = serde_json::from_str::<TimeseriesCurrencyProbe<'_>>(value.get())
                else {
                    continue;
                };

                // A value is present when either field has a non-null `raw`, which is when
                // `TimeseriesObservation::value` can read one.
                let has_value = [value.restated_value, value.reported_value]
                    .into_iter()
                    .any(|value| value.and_then(|value| value.raw).is_some());
                if !has_value {
                    continue;
                }

                needs_currency = true;
                let Some(code) = value
                    .currency_code
                    .map(str::trim)
                    .filter(|code| !code.is_empty())
                else {
                    continue;
                };

                if ResolvedCurrencyUnit::from_code(code).is_some() {
                    currency_code.get_or_insert_with(|| code.to_string());
                } else {
                    invalid_currency_code.get_or_insert_with(|| code.to_string());
                }
            }
        }
    }

    (currency_code.or(invalid_currency_code), needs_currency)
}

#[derive(serde::Deserialize)]
struct TimeseriesCurrencyProbe<'a> {
    #[serde(rename = "currencyCode")]
    currency_code: Option<&'a str>,
    #[serde(rename = "restatedValue")]
    #[serde(default, borrow)]
    restated_value: Option<TimeseriesValueProbe<'a>>,
    #[serde(rename = "reportedValue")]
    #[serde(default, borrow)]
    reported_value: Option<TimeseriesValueProbe<'a>>,
}

#[derive(serde::Deserialize, Clone, Copy)]
struct TimeseriesValueProbe<'a> {
    #[serde(default, borrow)]
    raw: Option<&'a serde_json::value::RawValue>,
}

/// Parses each value of one timeseries item. A value that doesn't parse is `None`, and an
/// item that isn't a list of values gives `None`.
fn parse_timeseries_values<'de, T>(
    values_json: &'de serde_json::value::RawValue,
) -> Option<Vec<Option<T>>>
where
    T: serde::Deserialize<'de>,
{
    let values =
        serde_json::from_str::<Vec<&'de serde_json::value::RawValue>>(values_json.get()).ok()?;

    Some(
        values
            .into_iter()
            .map(|value| serde_json::from_str(value.get()).ok())
            .collect(),
    )
}

/// The currency unit of one observation's value: the unit its own `currencyCode` names, or
/// the call's resolved `currency` when it has no code or when a currency override applies.
/// `None` for a code that isn't a currency.
fn timeseries_value_unit<'u>(
    currency_code: Option<&str>,
    currency: Option<&'u ResolvedCurrencyUnit>,
    ignore_value_currency_codes: bool,
) -> Option<std::borrow::Cow<'u, ResolvedCurrencyUnit>> {
    if ignore_value_currency_codes {
        return currency.map(std::borrow::Cow::Borrowed);
    }
    match nonempty(currency_code) {
        Some(code) => ResolvedCurrencyUnit::from_code(code).map(std::borrow::Cow::Owned),
        None => currency.map(std::borrow::Cow::Borrowed),
    }
}

fn parse_as_of_date(text: &str) -> Result<(NaiveDate, ReportingPeriod), YfError> {
    let date = NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map_err(|err| YfError::InvalidData(format!("invalid asOfDate {text:?}: {err}")))?;
    let period = ReportingPeriod::date(date)
        .map_err(|err| YfError::InvalidData(format!("invalid reporting period: {err}")))?;
    Ok((date, period))
}

/// Reads each observation of one timeseries item and calls `assign` with the row for the
/// observation's `asOfDate`, the observation and its value. The row is created on the first
/// value for its date, so observations without a value or a valid date create no row.
fn for_each_observation_value<'v, T, R>(
    values_json: &'v serde_json::value::RawValue,
    rows_map: &mut BTreeMap<NaiveDate, R>,
    create_row: fn(ReportingPeriod) -> R,
    mut assign: impl FnMut(&mut R, &TimeseriesObservation<'v, T>, T::Raw),
) where
    T: Copy + WireRaw,
    WireValue<T>: serde::Deserialize<'v>,
{
    let Some(observations) = parse_timeseries_values::<TimeseriesObservation<'v, T>>(values_json)
    else {
        return;
    };

    for observation in observations.iter().flatten() {
        let Some((date, period)) =
            nonempty(observation.as_of_date).and_then(|text| parse_as_of_date(text).ok())
        else {
            continue;
        };
        let Some(value) = observation.value() else {
            continue;
        };
        let row = rows_map.entry(date).or_insert_with(|| create_row(period));
        assign(row, observation, value);
    }
}

/// Converts a statement value to an amount in the statement's currency, such as `Money` or a
/// per-share `Price`.
type CurrencyConversion<V> = fn(Option<&ResolvedCurrencyUnit>, Option<paft::Decimal>) -> Option<V>;

fn process_statement_money_values<T>(
    item: TimeseriesItem<'_, T>,
    create_row: fn(ReportingPeriod) -> T,
    assign_money: fn(&mut T, TimeseriesType, Option<Money>),
) {
    process_statement_currency_values(item, create_row, money_in, assign_money);
}

fn process_statement_currency_values<T, V>(
    item: TimeseriesItem<'_, T>,
    create_row: fn(ReportingPeriod) -> T,
    convert: CurrencyConversion<V>,
    assign_amount: fn(&mut T, TimeseriesType, Option<V>),
) {
    let TimeseriesItem {
        series,
        values_json,
        rows_map,
        currency,
        ignore_value_currency_codes,
        ..
    } = item;

    for_each_observation_value::<RawDecimal, T>(
        values_json,
        rows_map,
        create_row,
        |row, observation, value| {
            let unit = timeseries_value_unit(
                observation.currency_code,
                currency,
                ignore_value_currency_codes,
            );
            let amount = convert(unit.as_deref(), Some(value));
            assign_amount(row, series, amount);
        },
    );
}

/// Assigns each observation's value as it is, for values that aren't money.
fn process_statement_values<'v, W, T>(
    item: TimeseriesItem<'v, T>,
    create_row: fn(ReportingPeriod) -> T,
    assign_value: fn(&mut T, TimeseriesType, Option<W::Raw>),
) where
    W: Copy + WireRaw,
    WireValue<W>: serde::Deserialize<'v>,
{
    let TimeseriesItem {
        series,
        values_json,
        rows_map,
        ..
    } = item;

    for_each_observation_value::<W, T>(values_json, rows_map, create_row, |row, _, value| {
        assign_value(row, series, Some(value));
    });
}

fn process_statement_quantity_values<T>(
    item: TimeseriesItem<'_, T>,
    create_row: fn(ReportingPeriod) -> T,
    assign_quantity: fn(&mut T, TimeseriesType, Option<QuantityAmount>),
) {
    let TimeseriesItem {
        series,
        values_json,
        rows_map,
        ..
    } = item;

    for_each_observation_value::<RawDecimal, T>(
        values_json,
        rows_map,
        create_row,
        |row, _, value| {
            assign_quantity(row, series, QuantityAmount::from_decimal(value).ok());
        },
    );
}

const fn empty_income_statement_row(period: ReportingPeriod) -> IncomeStatementRow {
    IncomeStatementRow {
        period,
        total_revenue: None,
        cost_of_revenue: None,
        gross_profit: None,
        research_and_development: None,
        selling_general_and_administrative: None,
        operating_expenses: None,
        operating_income: None,
        interest_income: None,
        net_interest_income: None,
        interest_expense: None,
        ebit: None,
        ebitda: None,
        pretax_income: None,
        income_tax_expense: None,
        depreciation_and_amortization: None,
        net_income_from_continuing_operations: None,
        net_income_including_noncontrolling_interests: None,
        net_income: None,
        net_income_common_stockholders: None,
        normalized_net_income: None,
        total_unusual_items: None,
        tax_effect_of_unusual_items: None,
        stock_based_compensation: None,
        tax_rate: None,
        basic_eps: None,
        diluted_eps: None,
        basic_average_shares: None,
        diluted_average_shares: None,
    }
}

fn assign_income_statement_money(
    row: &mut IncomeStatementRow,
    series: TimeseriesType,
    money: Option<Money>,
) {
    match series {
        income::TOTAL_REVENUE => row.total_revenue = money.map(Into::into),
        income::COST_OF_REVENUE => row.cost_of_revenue = money.map(Into::into),
        income::GROSS_PROFIT => row.gross_profit = money.map(Into::into),
        income::OPERATING_INCOME => row.operating_income = money.map(Into::into),
        income::EBIT => row.ebit = money.map(Into::into),
        income::NET_INCOME => row.net_income = money.map(Into::into),
        income::NET_INCOME_FROM_CONTINUING_OPERATIONS => {
            row.net_income_from_continuing_operations = money.map(Into::into);
        }
        income::NET_INCOME_INCLUDING_NONCONTROLLING_INTERESTS => {
            row.net_income_including_noncontrolling_interests = money.map(Into::into);
        }
        income::NET_INCOME_COMMON_STOCKHOLDERS => {
            row.net_income_common_stockholders = money.map(Into::into)
        }
        income::NORMALIZED_INCOME => row.normalized_net_income = money.map(Into::into),
        income::TOTAL_UNUSUAL_ITEMS => row.total_unusual_items = money.map(Into::into),
        income::TAX_EFFECT_OF_UNUSUAL_ITEMS => {
            row.tax_effect_of_unusual_items = money.map(Into::into)
        }
        // Interest expense is `InterestExpenseNetOfCapitalizedInterest` when Yahoo sends it,
        // otherwise `InterestExpenseCostOfRevenue`, which banks report instead. The items arrive
        // in any order.
        income::INTEREST_EXPENSE => {
            if money.is_some() {
                row.interest_expense = money.map(Into::into);
            }
        }
        income::INTEREST_EXPENSE_COST_OF_REVENUE => {
            if row.interest_expense.is_none() {
                row.interest_expense = money.map(Into::into);
            }
        }
        income::TAX_PROVISION => row.income_tax_expense = money.map(Into::into),
        // The data ID is the cash flow statement's add-back, which is positive. paft's income
        // rows carry expenses as negative amounts, so the amount is negated.
        income::DEPRECIATION_AND_AMORTIZATION => {
            row.depreciation_and_amortization = money
                .and_then(|money| (&money * -paft::Decimal::ONE).ok())
                .map(Into::into);
        }
        income::STOCK_BASED_COMPENSATION => row.stock_based_compensation = money.map(Into::into),
        income::RESEARCH_AND_DEVELOPMENT => row.research_and_development = money.map(Into::into),
        income::SELLING_GENERAL_AND_ADMINISTRATIVE => {
            row.selling_general_and_administrative = money.map(Into::into);
        }
        income::INTEREST_INCOME => row.interest_income = money.map(Into::into),
        income::NET_INTEREST_INCOME => row.net_interest_income = money.map(Into::into),
        _ => {}
    }
}

fn assign_income_statement_quantity(
    row: &mut IncomeStatementRow,
    series: TimeseriesType,
    quantity: Option<QuantityAmount>,
) {
    if series == income::DILUTED_AVERAGE_SHARES {
        row.diluted_average_shares = quantity.map(Into::into);
    }
}

fn assign_income_statement_ratio(
    row: &mut IncomeStatementRow,
    series: TimeseriesType,
    ratio: Option<paft::Decimal>,
) {
    if series == income::TAX_RATE {
        row.tax_rate = ratio.map(Into::into);
    }
}

fn process_income_statement_item(item: TimeseriesItem<'_, IncomeStatementRow>) {
    if item.series == income::DILUTED_AVERAGE_SHARES {
        process_statement_quantity_values(
            item,
            empty_income_statement_row,
            assign_income_statement_quantity,
        )
    } else if item.series == income::TAX_RATE {
        process_statement_values::<RawDecimal, _>(
            item,
            empty_income_statement_row,
            assign_income_statement_ratio,
        )
    } else {
        process_statement_money_values(
            item,
            empty_income_statement_row,
            assign_income_statement_money,
        )
    }
}

const fn empty_balance_sheet_row(period: ReportingPeriod) -> BalanceSheetRow {
    BalanceSheetRow {
        period,
        total_assets: None,
        total_liabilities: None,
        total_equity: None,
        common_stock_equity: None,
        cash: None,
        long_term_debt: None,
        shares_outstanding: None,
        treasury_shares: None,
        current_assets: None,
        current_liabilities: None,
        accounts_receivable: None,
        inventory: None,
        accounts_payable: None,
        net_property_plant_equipment: None,
        goodwill: None,
        intangible_assets: None,
        total_debt: None,
        current_debt: None,
        cash_and_short_term_investments: None,
        other_current_assets: None,
        other_current_liabilities: None,
        retained_earnings: None,
        common_stock: None,
        treasury_stock: None,
        minority_interest: None,
        working_capital: None,
        tangible_book_value: None,
        invested_capital: None,
        debt_maturities: None,
        operating_lease_maturities: None,
    }
}

fn assign_balance_sheet_money(
    row: &mut BalanceSheetRow,
    series: TimeseriesType,
    money: Option<Money>,
) {
    match series {
        balance::TOTAL_ASSETS => row.total_assets = money.map(Into::into),
        balance::TOTAL_LIABILITIES => row.total_liabilities = money.map(Into::into),
        balance::STOCKHOLDERS_EQUITY => row.total_equity = money.map(Into::into),
        balance::COMMON_STOCK_EQUITY => row.common_stock_equity = money.map(Into::into),
        balance::MINORITY_INTEREST => row.minority_interest = money.map(Into::into),
        balance::CASH => row.cash = money.map(Into::into),
        balance::LONG_TERM_DEBT => row.long_term_debt = money.map(Into::into),
        balance::CURRENT_DEBT => row.current_debt = money.map(Into::into),
        // Total debt is `DebtAndCapitalLeaseObligations` when Yahoo sends it, otherwise
        // `TotalDebt`, because a bank's `TotalDebt` includes customer deposits. The items
        // arrive in any order.
        balance::DEBT_AND_CAPITAL_LEASE_OBLIGATIONS => {
            if money.is_some() {
                row.total_debt = money.map(Into::into);
            }
        }
        balance::TOTAL_DEBT => {
            if row.total_debt.is_none() {
                row.total_debt = money.map(Into::into);
            }
        }
        balance::CASH_AND_SHORT_TERM_INVESTMENTS => {
            row.cash_and_short_term_investments = money.map(Into::into)
        }
        balance::CURRENT_ASSETS => row.current_assets = money.map(Into::into),
        balance::CURRENT_LIABILITIES => row.current_liabilities = money.map(Into::into),
        // Receivables are the current trade receivables, or, for companies without that
        // split such as banks, all trade receivables. The items arrive in any order.
        balance::TRADE_ACCOUNTS_RECEIVABLE_CURRENT => {
            if money.is_some() {
                row.accounts_receivable = money.map(Into::into);
            }
        }
        balance::TRADE_ACCOUNTS_RECEIVABLE => {
            if row.accounts_receivable.is_none() {
                row.accounts_receivable = money.map(Into::into);
            }
        }
        balance::INVENTORY => row.inventory = money.map(Into::into),
        balance::ACCOUNTS_PAYABLE => row.accounts_payable = money.map(Into::into),
        balance::NET_PPE => row.net_property_plant_equipment = money.map(Into::into),
        balance::GOODWILL => row.goodwill = money.map(Into::into),
        balance::OTHER_INTANGIBLE_ASSETS => row.intangible_assets = money.map(Into::into),
        balance::RETAINED_EARNINGS => row.retained_earnings = money.map(Into::into),
        balance::WORKING_CAPITAL => row.working_capital = money.map(Into::into),
        balance::TANGIBLE_BOOK_VALUE => row.tangible_book_value = money.map(Into::into),
        balance::INVESTED_CAPITAL => row.invested_capital = money.map(Into::into),
        _ => {
            if let Some(part) = maturity_part(&balance::DEBT_MATURITIES, series) {
                assign_maturity_part(&mut row.debt_maturities, part, money);
            } else if let Some(part) = maturity_part(&balance::OPERATING_LEASE_MATURITIES, series) {
                assign_maturity_part(&mut row.operating_lease_maturities, part, money);
            }
        }
    }
}

/// The position of `series` in a maturity schedule's data IDs, which follow the order of
/// `MaturitySchedule`'s fields.
fn maturity_part(schedule: &[TimeseriesType; 7], series: TimeseriesType) -> Option<usize> {
    schedule.iter().position(|part| *part == series)
}

/// Sets one part of a maturity schedule. The schedule is created by its first part with a
/// value, so it stays `None` when Yahoo sends no part for the period. Yahoo sends each part
/// independently: some companies report only a few of the years.
fn assign_maturity_part<T: LineItem<Value = MaturitySchedule> + From<MaturitySchedule>>(
    schedule: &mut Option<T>,
    part: usize,
    money: Option<Money>,
) {
    let Some(money) = money else {
        return;
    };
    let mut parts = schedule.value().cloned().unwrap_or(MaturitySchedule {
        year_1: None,
        year_2: None,
        year_3: None,
        year_4: None,
        year_5: None,
        beyond: None,
        total: None,
    });
    let field = match part {
        0 => &mut parts.year_1,
        1 => &mut parts.year_2,
        2 => &mut parts.year_3,
        3 => &mut parts.year_4,
        4 => &mut parts.year_5,
        5 => &mut parts.beyond,
        _ => &mut parts.total,
    };
    *field = Some(money);
    *schedule = Some(parts.into());
}

fn assign_balance_sheet_shares(
    row: &mut BalanceSheetRow,
    series: TimeseriesType,
    shares: Option<u64>,
) {
    match series {
        balance::COMMON_SHARES_OUTSTANDING => row.shares_outstanding = shares.map(Into::into),
        balance::COMMON_SHARES_TREASURY => row.treasury_shares = shares.map(Into::into),
        _ => {}
    }
}

fn process_balance_sheet_item(item: TimeseriesItem<'_, BalanceSheetRow>) {
    if balance::SHARE_COUNTS.contains(&item.series) {
        process_statement_values::<RawNumU64, _>(
            item,
            empty_balance_sheet_row,
            assign_balance_sheet_shares,
        )
    } else {
        process_statement_money_values(item, empty_balance_sheet_row, assign_balance_sheet_money)
    }
}

const fn empty_cashflow_row(period: ReportingPeriod) -> CashflowRow {
    CashflowRow {
        period,
        operating_cashflow: None,
        capital_expenditures: None,
        purchase_of_business: None,
        free_cash_flow: None,
        net_income: None,
        depreciation_and_amortization: None,
        stock_based_compensation: None,
        change_in_working_capital: None,
        investing_cashflow: None,
        financing_cashflow: None,
        issuance_of_debt: None,
        repayment_of_debt: None,
        repurchase_of_capital_stock: None,
        cash_dividends_paid: None,
        end_cash_position: None,
        income_taxes_paid: None,
        diluted_adjusted_funds_from_operations: None,
        diluted_adjusted_funds_from_operations_per_share: None,
    }
}

fn assign_cashflow_money(row: &mut CashflowRow, series: TimeseriesType, money: Option<Money>) {
    match series {
        cashflow::OPERATING_CASH_FLOW => row.operating_cashflow = money.map(Into::into),
        // Morningstar sends capital expenditure as a positive amount spent. paft's cash flow
        // rows carry outflows as negative amounts, so the amount is negated.
        cashflow::CAPITAL_EXPENDITURE_CALCULATED => {
            row.capital_expenditures = money
                .and_then(|money| (&money * -paft::Decimal::ONE).ok())
                .map(Into::into);
        }
        cashflow::PURCHASE_OF_BUSINESS => row.purchase_of_business = money.map(Into::into),
        cashflow::NET_INCOME => row.net_income = money.map(Into::into),
        cashflow::DEPRECIATION_AND_AMORTIZATION => {
            row.depreciation_and_amortization = money.map(Into::into)
        }
        cashflow::CASH_DIVIDENDS_PAID => row.cash_dividends_paid = money.map(Into::into),
        cashflow::STOCK_BASED_COMPENSATION => row.stock_based_compensation = money.map(Into::into),
        cashflow::REPURCHASE_OF_CAPITAL_STOCK => {
            row.repurchase_of_capital_stock = money.map(Into::into)
        }
        cashflow::CHANGE_IN_WORKING_CAPITAL => {
            row.change_in_working_capital = money.map(Into::into)
        }
        cashflow::INCOME_TAXES_PAID => row.income_taxes_paid = money.map(Into::into),
        cashflow::DILUTED_AFFO => {
            row.diluted_adjusted_funds_from_operations = money.map(Into::into)
        }
        _ => {}
    }
}

fn assign_cashflow_price(row: &mut CashflowRow, series: TimeseriesType, price: Option<Price>) {
    if series == cashflow::DILUTED_AFFO_PER_SHARE {
        row.diluted_adjusted_funds_from_operations_per_share = price.map(Into::into);
    }
}

fn process_cashflow_item(item: TimeseriesItem<'_, CashflowRow>) {
    if item.series == cashflow::DILUTED_AFFO_PER_SHARE {
        process_statement_currency_values(
            item,
            empty_cashflow_row,
            price_in_from_decimal,
            assign_cashflow_price,
        )
    } else {
        process_statement_money_values(item, empty_cashflow_row, assign_cashflow_money)
    }
}

/// The data IDs `lists` name, each once.
fn distinct_types(lists: &[&[TimeseriesType]]) -> Vec<TimeseriesType> {
    let mut distinct = Vec::new();
    for series in lists.iter().copied().flatten() {
        if !distinct.contains(series) {
            distinct.push(*series);
        }
    }
    distinct
}

/// Fetches a period's income statement, balance sheet and cash flow statement with one
/// timeseries request, which asks for each data ID once even where two statements read it.
/// The TTM has no balance sheet, so its request leaves the balance sheet's data IDs out.
pub(super) async fn financial_statements(
    client: &YfClient,
    symbol: &str,
    period: StatementPeriod,
    override_currency: Option<Currency>,
    options: &CallOptions,
) -> Result<FinancialStatementRows, YfError> {
    let income_types = [
        &income::MONETARY[..],
        &[income::DILUTED_AVERAGE_SHARES, income::TAX_RATE],
    ]
    .concat();
    let cashflow_types = [&cashflow::MONETARY[..], &[cashflow::DILUTED_AFFO_PER_SHARE]].concat();
    let (balance_monetary, balance_types) = if period == StatementPeriod::Ttm {
        (vec![], vec![])
    } else {
        let monetary = [
            &balance::MONETARY[..],
            &balance::DEBT_MATURITIES,
            &balance::OPERATING_LEASE_MATURITIES,
        ]
        .concat();
        let types = [&monetary[..], &balance::SHARE_COUNTS].concat();
        (monetary, types)
    };
    let types = distinct_types(&[&income_types, &balance_types, &cashflow_types]);
    let monetary_types = distinct_types(&[&income::MONETARY, &balance_monetary, &cashflow_types]);

    let mut income_rows = BTreeMap::new();
    let mut balance_rows = BTreeMap::new();
    let mut cashflow_rows = BTreeMap::new();
    fetch_timeseries_data(
        TimeseriesRequest {
            client,
            symbol,
            period,
            override_currency,
            options,
            types: &types,
            monetary_types: &monetary_types,
        },
        |series| {
            if income_types.contains(&series.series) {
                process_income_statement_item(series.item(&mut income_rows));
            }
            if balance_types.contains(&series.series) {
                process_balance_sheet_item(series.item(&mut balance_rows));
            }
            if cashflow_types.contains(&series.series) {
                process_cashflow_item(series.item(&mut cashflow_rows));
            }
        },
    )
    .await?;

    // Rows come newest first.
    let mut cashflow: Vec<CashflowRow> = cashflow_rows.into_values().rev().collect();
    // Free cash flow is operating cash flow minus capital expenditure, which reproduces the
    // figure Yahoo sent before its move to Morningstar. Capex is already negative here.
    for row in &mut cashflow {
        if let (Some(ocf), Some(capex)) = (
            row.operating_cashflow.value(),
            row.capital_expenditures.value(),
        ) {
            row.free_cash_flow = (ocf + capex).ok().map(Into::into);
        }
    }

    Ok(FinancialStatementRows {
        income_statement: income_rows.into_values().rev().collect(),
        balance_sheet: balance_rows.into_values().rev().collect(),
        cashflow,
    })
}

fn earnings_has_monetary_values(earnings: &crate::fundamentals::wire::EarningsNode<'_>) -> bool {
    let decimal_present = |value: &WireValue<crate::core::wire::RawDecimal>| {
        value.as_ref().and_then(|v| v.raw.as_ref()).is_some()
    };
    let f64_present = |value: &WireValue<crate::core::wire::RawNum<f64>>| {
        value.as_ref().and_then(|v| v.raw.as_ref()).is_some()
    };

    earnings.financials_chart.as_ref().is_some_and(|chart| {
        chart.yearly.as_ref().is_some_and(|rows| {
            rows.iter()
                .any(|row| decimal_present(&row.revenue) || decimal_present(&row.earnings))
        }) || chart.quarterly.as_ref().is_some_and(|rows| {
            rows.iter()
                .any(|row| decimal_present(&row.revenue) || decimal_present(&row.earnings))
        })
    }) || earnings.earnings_chart.as_ref().is_some_and(|chart| {
        chart.quarterly.as_ref().is_some_and(|rows| {
            rows.iter()
                .any(|row| f64_present(&row.actual) || f64_present(&row.estimate))
        })
    })
}

pub(super) async fn earnings(
    client: &YfClient,
    symbol: &str,
    override_currency: Option<Currency>,
    options: &CallOptions,
) -> Result<Earnings, YfError> {
    let body = fetch_modules_body(client, symbol, "earnings", options).await?;
    let root = parse_modules(&body)?;
    let Some(e) = module_ref(&root.earnings) else {
        return Ok(Earnings::default());
    };
    let financial_currency = e.financial_currency.as_ref().cloned();
    client.store_currency_hints(
        symbol,
        CurrencyHints::from_quote_summary_financial(financial_currency.as_deref()),
    );
    let currency = if earnings_has_monetary_values(e) {
        client
            .resolve_reporting_currency(
                symbol,
                override_currency,
                ReportingCurrencyEvidence::FinancialCurrency(financial_currency.as_deref()),
                options,
            )
            .await
            .ok()
            .map(ResolvedCurrency::into_unit)
    } else {
        None
    };
    let currency = currency.as_ref();

    let financials_chart = e.financials_chart.as_ref();
    let earnings_chart = e.earnings_chart.as_ref();

    let yearly = financials_chart
        .and_then(|chart| chart.yearly.as_ref())
        .map(|rows| {
            rows.iter()
                .filter_map(|y| {
                    let year = i32::try_from(y.date.as_ref().copied()?).ok()?;
                    let mut row = EarningsYear::new(year).ok()?;
                    row.revenue = money_in(currency, wire_raw(&y.revenue));
                    row.earnings = money_in(currency, wire_raw(&y.earnings));
                    Some(row)
                })
                .collect()
        })
        .unwrap_or_default();

    let quarterly = financials_chart
        .and_then(|chart| chart.quarterly.as_ref())
        .map(|rows| {
            rows.iter()
                .filter_map(|q| {
                    Some(EarningsQuarter {
                        period: period_from_wire(&q.date)?,
                        revenue: money_in(currency, wire_raw(&q.revenue)),
                        earnings: money_in(currency, wire_raw(&q.earnings)),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let quarterly_eps = earnings_chart
        .and_then(|chart| chart.quarterly.as_ref())
        .map(|rows| {
            rows.iter()
                .filter_map(|q| {
                    Some(EarningsQuarterEps {
                        period: period_from_wire(&q.date)?,
                        actual: price_in_from_f64(currency, wire_raw(&q.actual)),
                        estimate: price_in_from_f64(currency, wire_raw(&q.estimate)),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(Earnings {
        yearly,
        quarterly,
        quarterly_eps,
    })
}

pub(super) async fn calendar(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<super::Calendar, YfError> {
    let body = fetch_modules_body(client, symbol, "calendarEvents", options).await?;
    let root = parse_modules(&body)?;
    Ok(map_calendar(&root).unwrap_or_else(empty_calendar))
}

/// The calendar of a quote summary result, or `None` when Yahoo sent no usable
/// `calendarEvents` module.
pub(super) fn calendar_from_quote_summary_raw(
    raw: &serde_json::value::RawValue,
) -> Result<Option<super::Calendar>, YfError> {
    let root: super::wire::V10Result<'_> =
        serde_json::from_str(raw.get()).map_err(YfError::json)?;
    Ok(map_calendar(&root))
}

const fn empty_calendar() -> super::Calendar {
    super::Calendar {
        earnings_dates: Vec::new(),
        ex_dividend_date: None,
        dividend_payment_date: None,
    }
}

fn map_calendar(root: &super::wire::V10Result<'_>) -> Option<super::Calendar> {
    let calendar_events = module_ref(&root.calendar_events)?;

    let earnings_dates = calendar_earnings_dates(&calendar_events.earnings);
    Some(super::Calendar {
        earnings_dates,
        ex_dividend_date: calendar_date(&calendar_events.ex_dividend_date),
        dividend_payment_date: calendar_date(&calendar_events.dividend_date),
    })
}

fn calendar_earnings_dates(
    earnings: &BorrowedWireValue<'_, super::wire::CalendarEarningsNode<'_>>,
) -> Vec<DateTime<Utc>> {
    let Some(dates) = earnings
        .as_ref()
        .and_then(|earnings| earnings.earnings_date.as_ref())
    else {
        return Vec::new();
    };

    dates
        .iter()
        .filter_map(|date| i64_to_datetime(date.raw?).ok())
        .collect()
}

fn calendar_date(value: &WireValue<RawDate>) -> Option<NaiveDate> {
    i64_to_date(wire_raw(value)?).ok()
}

pub(super) async fn shares(
    client: &YfClient,
    symbol: &str,
    start: Option<chrono::DateTime<Utc>>,
    end: Option<chrono::DateTime<Utc>>,
    quarterly: bool,
    options: &CallOptions,
) -> Result<Vec<ShareCount>, YfError> {
    let symbol = normalize_symbol(symbol)?;
    let (start_ts, end_ts) = shares_window(start, end)?;
    let period = StatementPeriod::from_quarterly(quarterly);
    let type_key = balance::COMMON_SHARES_OUTSTANDING.name(period);

    let mut url = client.symbol_url(SymbolEndpoint::Timeseries, &symbol)?;
    url.query_pairs_mut()
        .append_pair("symbol", &symbol)
        .append_pair("type", &type_key)
        .append_pair("period1", &start_ts.to_string())
        .append_pair("period2", &end_ts.to_string());

    let body =
        fetch_timeseries_body(client, &symbol, "shares", period.prefix(), url, options).await?;

    let envelope: TimeseriesEnvelope<'_> = serde_json::from_str(&body).map_err(YfError::json)?;
    let result_vec = timeseries_results(envelope)?;

    let mut counts_by_date = BTreeMap::<NaiveDate, Option<u64>>::new();
    for item in result_vec {
        let Some(values_json) = item.values.get(type_key.as_str()) else {
            continue;
        };
        for_each_observation_value::<RawNumU64, _>(
            values_json,
            &mut counts_by_date,
            |_| None,
            |count, _, shares| *count = Some(shares),
        );
    }

    Ok(counts_by_date
        .into_iter()
        .filter_map(|(date, shares)| {
            Some(ShareCount {
                date,
                shares: shares?,
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, TimeZone, Utc};

    use super::{
        SECONDS_PER_DAY, SHARE_COUNT_LOOKBACK_DAYS, STATEMENT_LOOKBACK_DAYS, YfError,
        next_utc_midnight_timestamp, shares_window, window_ending_at_next_utc_midnight,
    };

    #[test]
    fn statement_window_is_stable_within_utc_day() {
        let morning = Utc.with_ymd_and_hms(2026, 5, 28, 1, 2, 3).unwrap();
        let evening = Utc.with_ymd_and_hms(2026, 5, 28, 23, 59, 59).unwrap();
        let expected_end = Utc.with_ymd_and_hms(2026, 5, 29, 0, 0, 0).unwrap();

        let morning_window = window_ending_at_next_utc_midnight(morning, STATEMENT_LOOKBACK_DAYS);
        let evening_window = window_ending_at_next_utc_midnight(evening, STATEMENT_LOOKBACK_DAYS);

        assert_eq!(morning_window, evening_window);
        assert_eq!(morning_window.1, expected_end.timestamp());
        assert_eq!(
            morning_window.1 - morning_window.0,
            STATEMENT_LOOKBACK_DAYS * SECONDS_PER_DAY
        );
    }

    #[test]
    fn next_utc_midnight_advances_at_utc_boundary() {
        let before_midnight = Utc.with_ymd_and_hms(2026, 5, 28, 23, 59, 59).unwrap();
        let at_midnight = Utc.with_ymd_and_hms(2026, 5, 29, 0, 0, 0).unwrap();

        assert_eq!(
            next_utc_midnight_timestamp(before_midnight),
            at_midnight.timestamp()
        );
        assert_eq!(
            next_utc_midnight_timestamp(at_midnight),
            Utc.with_ymd_and_hms(2026, 5, 30, 0, 0, 0)
                .unwrap()
                .timestamp()
        );
    }

    #[test]
    fn shares_window_defaults_start_from_effective_end() {
        let end = Utc.with_ymd_and_hms(2026, 5, 28, 12, 34, 56).unwrap();
        let expected_start = end - Duration::days(SHARE_COUNT_LOOKBACK_DAYS);

        let (start_ts, end_ts) = shares_window(None, Some(end)).unwrap();

        assert_eq!(end_ts, end.timestamp());
        assert_eq!(start_ts, expected_start.timestamp());
    }

    #[test]
    fn shares_window_respects_explicit_start() {
        let start = Utc.with_ymd_and_hms(2024, 1, 2, 3, 4, 5).unwrap();
        let end = Utc.with_ymd_and_hms(2026, 5, 28, 12, 34, 56).unwrap();

        let (start_ts, end_ts) = shares_window(Some(start), Some(end)).unwrap();

        assert_eq!(start_ts, start.timestamp());
        assert_eq!(end_ts, end.timestamp());
    }

    #[test]
    fn shares_window_rejects_inverted_range() {
        let start = Utc.with_ymd_and_hms(2026, 5, 28, 12, 34, 56).unwrap();
        let end = Utc.with_ymd_and_hms(2024, 1, 2, 3, 4, 5).unwrap();

        let err = shares_window(Some(start), Some(end)).unwrap_err();

        assert!(matches!(err, YfError::InvalidDates));
    }
}
