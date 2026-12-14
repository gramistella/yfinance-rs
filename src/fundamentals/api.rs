use chrono::{DateTime, Duration, NaiveDate, Utc};
use std::collections::BTreeMap;

use crate::{
    core::{
        CallOptions, DataQuality, ProjectionContext, ProjectionIssue, YfClient, YfError,
        YfResponse,
        client::{CacheEndpoint, SymbolEndpoint, normalize_symbol},
        conversions::i64_to_date,
        currency_resolver::{
            CurrencyHints, CurrencyPurpose, ReportingCurrencyEvidence, ResolvedCurrencyUnit,
            project_currency_resolution,
        },
        diagnostics::{
            WireProjection, WireRaw, optional_money_decimal_with_currency_issue,
            optional_price_decimal_with_currency_issue, optional_price_f64_with_currency_issue,
            required_parsed, required_period, required_timestamp,
        },
        wire::{BorrowedWireValue, RawDate, RawDecimal, RawNumU64, WireField, WireValue},
    },
    fundamentals::wire::{TimeseriesData, TimeseriesEnvelope},
};
use paft::domain::ReportingPeriod;
use paft::fundamentals::profile::ShareCount;
use paft::money::{Currency, Money, Price, QuantityAmount};
use url::Url;

use super::fetch::{fetch_modules_body, parse_modules};
use super::timeseries_types::{TimeseriesType, balance, cashflow, income};
use super::{
    BalanceSheetRow, CashflowRow, Earnings, EarningsQuarter, EarningsQuarterEps, EarningsYear,
    IncomeStatementRow, MaturitySchedule, StatementPeriod,
};

const SECONDS_PER_DAY: i64 = 24 * 60 * 60;
const STATEMENT_LOOKBACK_DAYS: i64 = 365 * 5;
// Matches Python yfinance's get_shares_full(start=None, end=None) default.
const SHARE_COUNT_LOOKBACK_DAYS: i64 = 548;

fn module_ref<'a, T>(
    ctx: &mut ProjectionContext,
    feature: &'static str,
    field: &'static str,
    value: &'a impl WireField<T>,
) -> Result<Option<&'a T>, YfError> {
    if let Some(details) = value.invalid_details() {
        ctx.provider_feature_unavailable(
            feature,
            ProjectionIssue::InvalidField {
                field,
                details: details.to_string(),
            },
        )?;
        return Ok(None);
    }

    Ok(value.as_ref())
}

fn required_i64_from_wire(
    ctx: &mut ProjectionContext,
    item: &'static str,
    key: Option<&str>,
    field: &'static str,
    value: &WireValue<i64>,
) -> Result<Option<i64>, YfError> {
    match value {
        WireValue::Valid(value) => Ok(Some(*value)),
        WireValue::Missing => {
            ctx.dropped_item(item, key, ProjectionIssue::MissingRequiredField { field })?;
            Ok(None)
        }
        WireValue::Invalid(details) => {
            ctx.dropped_item(
                item,
                key,
                ProjectionIssue::InvalidField {
                    field,
                    details: details.to_string(),
                },
            )?;
            Ok(None)
        }
    }
}

fn required_period_from_wire(
    ctx: &mut ProjectionContext,
    item: &'static str,
    key: Option<&str>,
    field: &'static str,
    value: &WireValue<String>,
) -> Result<Option<ReportingPeriod>, YfError> {
    if let Some(details) = value.invalid_details() {
        ctx.dropped_item(
            item,
            key,
            ProjectionIssue::InvalidField {
                field,
                details: details.to_string(),
            },
        )?;
        return Ok(None);
    }

    required_period(ctx, item, key, field, value.as_ref().map(String::as_str))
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
    fn value(&self, ctx: &mut ProjectionContext, key: &str) -> Result<Option<T::Raw>, YfError> {
        if let Some(value) = self.restated_value.optional_raw_field(
            ctx,
            "timeseries.restatedValue",
            Some(key),
            "restatedValue",
        )? {
            return Ok(Some(value));
        }
        if self.restated_value.invalid_details().is_some() {
            return Ok(None);
        }
        self.reported_value.optional_raw_field(
            ctx,
            "timeseries.reportedValue",
            Some(key),
            "reportedValue",
        )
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
    endpoint_name: &'static str,
}

struct TimeseriesItem<'a, T> {
    series: TimeseriesType,
    key: &'a str,
    values_json: &'a serde_json::value::RawValue,
    rows_map: &'a mut BTreeMap<NaiveDate, T>,
    currency: Option<&'a ResolvedCurrencyUnit>,
    currency_issue: Option<&'a ProjectionIssue>,
    expected_currency_code: Option<&'a str>,
    ignore_value_currency_codes: bool,
    ctx: &'a mut ProjectionContext,
}

async fn fetch_timeseries_data<T, F>(
    request: TimeseriesRequest<'_>,
    mut process_item: F,
) -> Result<YfResponse<Vec<T>>, YfError>
where
    F: for<'a> FnMut(TimeseriesItem<'a, T>) -> Result<(), YfError>,
{
    let TimeseriesRequest {
        client,
        symbol,
        period,
        override_currency,
        options,
        types,
        monetary_types,
        endpoint_name,
    } = request;
    let symbol = normalize_symbol(symbol)?;

    let mut ctx = ProjectionContext::new(endpoint_name, options.data_quality());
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
        endpoint_name,
        period.prefix(),
        url,
        options,
    )
    .await?;

    let envelope: TimeseriesEnvelope<'_> = serde_json::from_str(&body).map_err(YfError::json)?;
    let result_vec = timeseries_results(envelope)?;

    if result_vec.is_empty() {
        return Ok(ctx.finish(vec![]));
    }

    let (direct_currency, needs_currency) =
        timeseries_currency_evidence(&result_vec, &monetary_names);
    let (currency, currency_issue) = if needs_currency {
        let projected_currency = project_currency_resolution(
            &mut ctx,
            &symbol,
            CurrencyPurpose::Reporting,
            direct_currency.as_deref(),
            client
                .resolve_reporting_currency(
                    &symbol,
                    override_currency,
                    ReportingCurrencyEvidence::TimeseriesCurrencyCode(direct_currency.as_deref()),
                    options,
                )
                .await,
        )?;
        let currency_issue = projected_currency.issue().cloned();
        (projected_currency.into_unit(), currency_issue)
    } else {
        (None, None)
    };

    let mut rows_map = BTreeMap::<NaiveDate, T>::new();

    for item in result_vec {
        if item_is_empty_metadata(&item) {
            continue;
        }
        if item.values.is_empty() {
            ctx.dropped_item(
                "timeseries_item",
                None,
                ProjectionIssue::MissingRequiredField { field: "values" },
            )?;
            continue;
        }

        for (key, values_json) in item.values {
            let Some((series, _)) = type_names.iter().find(|(_, name)| *name == key) else {
                continue;
            };
            process_item(TimeseriesItem {
                series: *series,
                key: &key,
                values_json,
                rows_map: &mut rows_map,
                currency: currency.as_ref(),
                currency_issue: currency_issue.as_ref(),
                expected_currency_code: direct_currency.as_deref(),
                ignore_value_currency_codes: has_currency_override,
                ctx: &mut ctx,
            })?;
        }
    }

    Ok(ctx.finish(rows_map.into_values().rev().collect()))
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

fn parse_timeseries_values<'de, T>(
    ctx: &mut ProjectionContext,
    key: &str,
    values_json: &'de serde_json::value::RawValue,
) -> Result<Option<Vec<Option<T>>>, YfError>
where
    T: serde::Deserialize<'de>,
{
    let values =
        match serde_json::from_str::<Vec<&'de serde_json::value::RawValue>>(values_json.get()) {
            Ok(values) => values,
            Err(err) => {
                ctx.dropped_item(
                    "timeseries_item",
                    Some(key),
                    ProjectionIssue::InvalidField {
                        field: "values",
                        details: err.to_string(),
                    },
                )?;
                return Ok(None);
            }
        };

    let mut parsed = Vec::with_capacity(values.len());
    for (idx, value) in values.into_iter().enumerate() {
        match serde_json::from_str(value.get()) {
            Ok(value) => parsed.push(Some(value)),
            Err(err) => {
                parsed.push(None);
                let value_key = format!("{key}[{idx}]");
                ctx.dropped_item(
                    "timeseries_value",
                    Some(&value_key),
                    ProjectionIssue::InvalidField {
                        field: "values",
                        details: err.to_string(),
                    },
                )?;
            }
        }
    }

    Ok(Some(parsed))
}

fn timeseries_value_currency_issue(
    currency_code: Option<&str>,
    expected_code: Option<&str>,
    ignore_value_currency_codes: bool,
) -> Option<ProjectionIssue> {
    if ignore_value_currency_codes {
        return None;
    }

    let code = currency_code
        .map(str::trim)
        .filter(|code| !code.is_empty())?;

    let Some(unit) = ResolvedCurrencyUnit::from_code(code) else {
        return Some(ProjectionIssue::InvalidCurrency {
            code: code.to_string(),
        });
    };

    if let Some(expected) = expected_code
        .map(str::trim)
        .filter(|expected| !expected.is_empty())
        && let Some(expected_unit) = ResolvedCurrencyUnit::from_code(expected)
        && expected_unit != unit
    {
        return Some(ProjectionIssue::InvalidField {
            field: "currencyCode",
            details: format!("conflicting timeseries currencyCode values: {expected} and {code}"),
        });
    }

    None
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
/// value for its date, so observations without a value create no row.
fn for_each_observation_value<'v, T, R>(
    ctx: &mut ProjectionContext,
    key: &str,
    values_json: &'v serde_json::value::RawValue,
    rows_map: &mut BTreeMap<NaiveDate, R>,
    create_row: fn(ReportingPeriod) -> R,
    mut assign: impl FnMut(
        &mut ProjectionContext,
        &mut R,
        &TimeseriesObservation<'v, T>,
        T::Raw,
        &str,
    ) -> Result<(), YfError>,
) -> Result<(), YfError>
where
    T: Copy + WireRaw,
    WireValue<T>: serde::Deserialize<'v>,
{
    let Some(observations) =
        parse_timeseries_values::<TimeseriesObservation<'v, T>>(ctx, key, values_json)?
    else {
        return Ok(());
    };

    for observation in observations.iter().flatten() {
        let Some((date, period)) = required_parsed(
            ctx,
            "timeseries_value",
            Some(key),
            "asOfDate",
            observation.as_of_date,
            parse_as_of_date,
        )?
        else {
            continue;
        };
        let row_key = format!("{key}@{date}");
        let Some(value) = observation.value(ctx, &row_key)? else {
            continue;
        };
        let row = rows_map.entry(date).or_insert_with(|| create_row(period));
        assign(ctx, row, observation, value, &row_key)?;
    }

    Ok(())
}

/// Converts a statement value to an amount in the statement's currency, such as `Money` or a
/// per-share `Price`.
type CurrencyConversion<V> = fn(
    &mut ProjectionContext,
    &'static str,
    Option<&str>,
    Option<&ResolvedCurrencyUnit>,
    Option<&ProjectionIssue>,
    Option<paft::Decimal>,
    &'static str,
) -> Result<Option<V>, YfError>;

fn process_statement_money_values<T>(
    item: TimeseriesItem<'_, T>,
    create_row: fn(ReportingPeriod) -> T,
    assign_money: fn(&mut T, TimeseriesType, Option<Money>),
) -> Result<(), YfError> {
    process_statement_currency_values(
        item,
        create_row,
        optional_money_decimal_with_currency_issue,
        assign_money,
    )
}

fn process_statement_currency_values<T, V>(
    item: TimeseriesItem<'_, T>,
    create_row: fn(ReportingPeriod) -> T,
    convert: CurrencyConversion<V>,
    assign_amount: fn(&mut T, TimeseriesType, Option<V>),
) -> Result<(), YfError> {
    let TimeseriesItem {
        series,
        key,
        values_json,
        rows_map,
        currency,
        currency_issue,
        expected_currency_code,
        ignore_value_currency_codes,
        ctx,
    } = item;

    for_each_observation_value::<RawDecimal, T>(
        ctx,
        key,
        values_json,
        rows_map,
        create_row,
        |ctx, row, observation, value, row_key| {
            let amount = match timeseries_value_currency_issue(
                observation.currency_code,
                expected_currency_code,
                ignore_value_currency_codes,
            ) {
                Some(issue) => {
                    ctx.omitted_present_field("timeseries.value", Some(row_key), issue)?;
                    None
                }
                None => convert(
                    ctx,
                    "timeseries.value",
                    Some(row_key),
                    currency,
                    currency_issue,
                    Some(value),
                    "statement monetary value",
                )?,
            };
            assign_amount(row, series, amount);
            Ok(())
        },
    )
}

/// Assigns each observation's value as it is, for values that aren't money.
fn process_statement_values<'v, W, T>(
    item: TimeseriesItem<'v, T>,
    create_row: fn(ReportingPeriod) -> T,
    assign_value: fn(&mut T, TimeseriesType, Option<W::Raw>),
) -> Result<(), YfError>
where
    W: Copy + WireRaw,
    WireValue<W>: serde::Deserialize<'v>,
{
    let TimeseriesItem {
        series,
        key,
        values_json,
        rows_map,
        ctx,
        ..
    } = item;

    for_each_observation_value::<W, T>(
        ctx,
        key,
        values_json,
        rows_map,
        create_row,
        |_, row, _, value, _| {
            assign_value(row, series, Some(value));
            Ok(())
        },
    )
}

fn process_statement_quantity_values<T>(
    item: TimeseriesItem<'_, T>,
    create_row: fn(ReportingPeriod) -> T,
    assign_quantity: fn(&mut T, TimeseriesType, Option<QuantityAmount>),
) -> Result<(), YfError> {
    let TimeseriesItem {
        series,
        key,
        values_json,
        rows_map,
        ctx,
        ..
    } = item;

    for_each_observation_value::<RawDecimal, T>(
        ctx,
        key,
        values_json,
        rows_map,
        create_row,
        |ctx, row, _, value, row_key| {
            let quantity = if let Ok(quantity) = QuantityAmount::from_decimal(value) {
                Some(quantity)
            } else {
                ctx.omitted_present_field(
                    "timeseries.value",
                    Some(row_key),
                    ProjectionIssue::ConversionFailed {
                        target: "QuantityAmount",
                    },
                )?;
                None
            };
            assign_quantity(row, series, quantity);
            Ok(())
        },
    )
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
        income::TOTAL_REVENUE => row.total_revenue = money,
        income::COST_OF_REVENUE => row.cost_of_revenue = money,
        income::GROSS_PROFIT => row.gross_profit = money,
        income::OPERATING_INCOME => row.operating_income = money,
        income::EBIT => row.ebit = money,
        income::NET_INCOME => row.net_income = money,
        income::NET_INCOME_FROM_CONTINUING_OPERATIONS => {
            row.net_income_from_continuing_operations = money;
        }
        income::NET_INCOME_INCLUDING_NONCONTROLLING_INTERESTS => {
            row.net_income_including_noncontrolling_interests = money;
        }
        income::NET_INCOME_COMMON_STOCKHOLDERS => row.net_income_common_stockholders = money,
        income::NORMALIZED_INCOME => row.normalized_net_income = money,
        income::TOTAL_UNUSUAL_ITEMS => row.total_unusual_items = money,
        income::TAX_EFFECT_OF_UNUSUAL_ITEMS => row.tax_effect_of_unusual_items = money,
        // Interest expense is `InterestExpenseNetOfCapitalizedInterest` when Yahoo sends it,
        // otherwise `InterestExpenseCostOfRevenue`, which banks report instead. The items arrive
        // in any order.
        income::INTEREST_EXPENSE => {
            if money.is_some() {
                row.interest_expense = money;
            }
        }
        income::INTEREST_EXPENSE_COST_OF_REVENUE => {
            if row.interest_expense.is_none() {
                row.interest_expense = money;
            }
        }
        income::TAX_PROVISION => row.income_tax_expense = money,
        // The data ID is the cash flow statement's add-back, which is positive. paft's income
        // rows carry expenses as negative amounts, so the amount is negated.
        income::DEPRECIATION_AND_AMORTIZATION => {
            row.depreciation_and_amortization =
                money.and_then(|money| (&money * -paft::Decimal::ONE).ok());
        }
        income::STOCK_BASED_COMPENSATION => row.stock_based_compensation = money,
        income::RESEARCH_AND_DEVELOPMENT => row.research_and_development = money,
        income::SELLING_GENERAL_AND_ADMINISTRATIVE => {
            row.selling_general_and_administrative = money;
        }
        income::INTEREST_INCOME => row.interest_income = money,
        income::NET_INTEREST_INCOME => row.net_interest_income = money,
        _ => {}
    }
}

fn assign_income_statement_quantity(
    row: &mut IncomeStatementRow,
    series: TimeseriesType,
    quantity: Option<QuantityAmount>,
) {
    if series == income::DILUTED_AVERAGE_SHARES {
        row.diluted_average_shares = quantity;
    }
}

fn assign_income_statement_ratio(
    row: &mut IncomeStatementRow,
    series: TimeseriesType,
    ratio: Option<paft::Decimal>,
) {
    if series == income::TAX_RATE {
        row.tax_rate = ratio;
    }
}

fn process_income_statement_item(
    item: TimeseriesItem<'_, IncomeStatementRow>,
) -> Result<(), YfError> {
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

pub(super) async fn income_statement(
    client: &YfClient,
    symbol: &str,
    period: StatementPeriod,
    override_currency: Option<Currency>,
    options: &CallOptions,
) -> Result<YfResponse<Vec<IncomeStatementRow>>, YfError> {
    let types = [
        &income::MONETARY[..],
        &[income::DILUTED_AVERAGE_SHARES, income::TAX_RATE],
    ]
    .concat();

    fetch_timeseries_data(
        TimeseriesRequest {
            client,
            symbol,
            period,
            override_currency,
            options,
            types: &types,
            monetary_types: &income::MONETARY,
            endpoint_name: "income_statement",
        },
        process_income_statement_item,
    )
    .await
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
        balance::TOTAL_ASSETS => row.total_assets = money,
        balance::TOTAL_LIABILITIES => row.total_liabilities = money,
        balance::STOCKHOLDERS_EQUITY => row.total_equity = money,
        balance::COMMON_STOCK_EQUITY => row.common_stock_equity = money,
        balance::MINORITY_INTEREST => row.minority_interest = money,
        balance::CASH => row.cash = money,
        balance::LONG_TERM_DEBT => row.long_term_debt = money,
        balance::CURRENT_DEBT => row.current_debt = money,
        // Total debt is `DebtAndCapitalLeaseObligations` when Yahoo sends it, otherwise
        // `TotalDebt`, because a bank's `TotalDebt` includes customer deposits. The items
        // arrive in any order.
        balance::DEBT_AND_CAPITAL_LEASE_OBLIGATIONS => {
            if money.is_some() {
                row.total_debt = money;
            }
        }
        balance::TOTAL_DEBT => {
            if row.total_debt.is_none() {
                row.total_debt = money;
            }
        }
        balance::CASH_AND_SHORT_TERM_INVESTMENTS => row.cash_and_short_term_investments = money,
        balance::CURRENT_ASSETS => row.current_assets = money,
        balance::CURRENT_LIABILITIES => row.current_liabilities = money,
        // Receivables are the current trade receivables, or, for companies without that
        // split such as banks, all trade receivables. The items arrive in any order.
        balance::TRADE_ACCOUNTS_RECEIVABLE_CURRENT => {
            if money.is_some() {
                row.accounts_receivable = money;
            }
        }
        balance::TRADE_ACCOUNTS_RECEIVABLE => {
            if row.accounts_receivable.is_none() {
                row.accounts_receivable = money;
            }
        }
        balance::INVENTORY => row.inventory = money,
        balance::ACCOUNTS_PAYABLE => row.accounts_payable = money,
        balance::NET_PPE => row.net_property_plant_equipment = money,
        balance::GOODWILL => row.goodwill = money,
        balance::OTHER_INTANGIBLE_ASSETS => row.intangible_assets = money,
        balance::WORKING_CAPITAL => row.working_capital = money,
        balance::TANGIBLE_BOOK_VALUE => row.tangible_book_value = money,
        balance::INVESTED_CAPITAL => row.invested_capital = money,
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
fn assign_maturity_part(
    schedule: &mut Option<MaturitySchedule>,
    part: usize,
    money: Option<Money>,
) {
    let Some(money) = money else {
        return;
    };
    let schedule = schedule.get_or_insert(MaturitySchedule {
        year_1: None,
        year_2: None,
        year_3: None,
        year_4: None,
        year_5: None,
        beyond: None,
        total: None,
    });
    let field = match part {
        0 => &mut schedule.year_1,
        1 => &mut schedule.year_2,
        2 => &mut schedule.year_3,
        3 => &mut schedule.year_4,
        4 => &mut schedule.year_5,
        5 => &mut schedule.beyond,
        _ => &mut schedule.total,
    };
    *field = Some(money);
}

fn assign_balance_sheet_shares(
    row: &mut BalanceSheetRow,
    series: TimeseriesType,
    shares: Option<u64>,
) {
    match series {
        balance::COMMON_SHARES_OUTSTANDING => row.shares_outstanding = shares,
        balance::COMMON_SHARES_TREASURY => row.treasury_shares = shares,
        _ => {}
    }
}

fn process_balance_sheet_item(item: TimeseriesItem<'_, BalanceSheetRow>) -> Result<(), YfError> {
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

pub(super) async fn balance_sheet(
    client: &YfClient,
    symbol: &str,
    period: StatementPeriod,
    override_currency: Option<Currency>,
    options: &CallOptions,
) -> Result<YfResponse<Vec<BalanceSheetRow>>, YfError> {
    let types = [
        &balance::MONETARY[..],
        &balance::DEBT_MATURITIES,
        &balance::OPERATING_LEASE_MATURITIES,
        &balance::SHARE_COUNTS,
    ]
    .concat();
    let monetary_types = [
        &balance::MONETARY[..],
        &balance::DEBT_MATURITIES,
        &balance::OPERATING_LEASE_MATURITIES,
    ]
    .concat();

    fetch_timeseries_data(
        TimeseriesRequest {
            client,
            symbol,
            period,
            override_currency,
            options,
            types: &types,
            monetary_types: &monetary_types,
            endpoint_name: "balance_sheet",
        },
        process_balance_sheet_item,
    )
    .await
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
        cashflow::OPERATING_CASH_FLOW => row.operating_cashflow = money,
        // Morningstar sends capital expenditure as a positive amount spent. paft's cash flow
        // rows carry outflows as negative amounts, so the amount is negated.
        cashflow::CAPITAL_EXPENDITURE_CALCULATED => {
            row.capital_expenditures = money.and_then(|money| (&money * -paft::Decimal::ONE).ok());
        }
        cashflow::PURCHASE_OF_BUSINESS => row.purchase_of_business = money,
        cashflow::NET_INCOME => row.net_income = money,
        cashflow::DEPRECIATION_AND_AMORTIZATION => row.depreciation_and_amortization = money,
        cashflow::CASH_DIVIDENDS_PAID => row.cash_dividends_paid = money,
        cashflow::STOCK_BASED_COMPENSATION => row.stock_based_compensation = money,
        cashflow::REPURCHASE_OF_CAPITAL_STOCK => row.repurchase_of_capital_stock = money,
        cashflow::CHANGE_IN_WORKING_CAPITAL => row.change_in_working_capital = money,
        cashflow::INCOME_TAXES_PAID => row.income_taxes_paid = money,
        cashflow::DILUTED_AFFO => row.diluted_adjusted_funds_from_operations = money,
        _ => {}
    }
}

fn assign_cashflow_price(row: &mut CashflowRow, series: TimeseriesType, price: Option<Price>) {
    if series == cashflow::DILUTED_AFFO_PER_SHARE {
        row.diluted_adjusted_funds_from_operations_per_share = price;
    }
}

fn process_cashflow_item(item: TimeseriesItem<'_, CashflowRow>) -> Result<(), YfError> {
    if item.series == cashflow::DILUTED_AFFO_PER_SHARE {
        process_statement_currency_values(
            item,
            empty_cashflow_row,
            optional_price_decimal_with_currency_issue,
            assign_cashflow_price,
        )
    } else {
        process_statement_money_values(item, empty_cashflow_row, assign_cashflow_money)
    }
}

pub(super) async fn cashflow(
    client: &YfClient,
    symbol: &str,
    period: StatementPeriod,
    override_currency: Option<Currency>,
    options: &CallOptions,
) -> Result<YfResponse<Vec<CashflowRow>>, YfError> {
    let types = [&cashflow::MONETARY[..], &[cashflow::DILUTED_AFFO_PER_SHARE]].concat();
    let mut result = fetch_timeseries_data(
        TimeseriesRequest {
            client,
            symbol,
            period,
            override_currency,
            options,
            types: &types,
            monetary_types: &types,
            endpoint_name: "cash_flow",
        },
        process_cashflow_item,
    )
    .await?;

    // Free cash flow is operating cash flow minus capital expenditure, which reproduces the
    // figure Yahoo sent before its move to Morningstar. Capex is already negative here.
    for row in &mut result.data {
        if let (Some(ocf), Some(capex)) = (&row.operating_cashflow, &row.capital_expenditures) {
            row.free_cash_flow = (ocf + capex).ok();
        }
    }

    Ok(result)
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

#[allow(clippy::too_many_lines)]
pub(super) async fn earnings(
    client: &YfClient,
    symbol: &str,
    override_currency: Option<Currency>,
    options: &CallOptions,
) -> Result<YfResponse<Earnings>, YfError> {
    let mut ctx = ProjectionContext::new("earnings", options.data_quality());
    let body = fetch_modules_body(client, symbol, "earnings", options).await?;
    let root = parse_modules(&body)?;
    let Some(e) = module_ref(&mut ctx, "earnings", "earnings", &root.earnings)? else {
        ctx.unavailable_feature("earnings")?;
        return Ok(ctx.finish(Earnings::default()));
    };
    let financial_currency = e.financial_currency.optional_cloned_field(
        &mut ctx,
        "earnings.financialCurrency",
        Some(symbol),
        "financialCurrency",
    )?;
    client.store_currency_hints(
        symbol,
        CurrencyHints::from_quote_summary_financial(financial_currency.as_deref()),
    );
    let (currency, currency_issue) = if earnings_has_monetary_values(e) {
        let projected_currency = project_currency_resolution(
            &mut ctx,
            symbol,
            CurrencyPurpose::Reporting,
            financial_currency.as_deref(),
            client
                .resolve_reporting_currency(
                    symbol,
                    override_currency,
                    ReportingCurrencyEvidence::FinancialCurrency(financial_currency.as_deref()),
                    options,
                )
                .await,
        )?;
        let currency_issue = projected_currency.issue().cloned();
        (projected_currency.into_unit(), currency_issue)
    } else {
        (None, None)
    };

    let financials_chart = e.financials_chart.optional_ref_field(
        &mut ctx,
        "earnings.financialsChart",
        None,
        "financialsChart",
    )?;
    let earnings_chart = e.earnings_chart.optional_ref_field(
        &mut ctx,
        "earnings.earningsChart",
        None,
        "earningsChart",
    )?;

    let mut yearly = Vec::new();
    if let Some(financials_chart) = financials_chart
        && let Some(rows) = financials_chart.yearly.optional_ref_field(
            &mut ctx,
            "earnings.financialsChart.yearly",
            None,
            "yearly",
        )?
    {
        for y in rows {
            let Some(date) =
                required_i64_from_wire(&mut ctx, "earnings_year", None, "date", &y.date)?
            else {
                continue;
            };
            let Ok(year) = i32::try_from(date) else {
                let key = date.to_string();
                ctx.dropped_item(
                    "earnings_year",
                    Some(&key),
                    ProjectionIssue::InvalidField {
                        field: "date",
                        details: "year outside i32 range".into(),
                    },
                )?;
                continue;
            };
            let mut row = match EarningsYear::new(year) {
                Ok(row) => row,
                Err(err) => {
                    let key = year.to_string();
                    ctx.dropped_item(
                        "earnings_year",
                        Some(&key),
                        ProjectionIssue::InvalidField {
                            field: "date",
                            details: err.to_string(),
                        },
                    )?;
                    continue;
                }
            };
            let year_key = Some(year.to_string());
            let revenue = y
                .revenue
                .optional_copied_field(
                    &mut ctx,
                    "financialsChart.yearly[].revenue",
                    year_key.as_deref(),
                    "revenue",
                )?
                .and_then(|raw| raw.raw);
            let earnings = y
                .earnings
                .optional_copied_field(
                    &mut ctx,
                    "financialsChart.yearly[].earnings",
                    year_key.as_deref(),
                    "earnings",
                )?
                .and_then(|raw| raw.raw);
            row.revenue = optional_money_decimal_with_currency_issue(
                &mut ctx,
                "financialsChart.yearly[].revenue",
                year_key.as_deref(),
                currency.as_ref(),
                currency_issue.as_ref(),
                revenue,
                "earnings monetary value",
            )?;
            row.earnings = optional_money_decimal_with_currency_issue(
                &mut ctx,
                "financialsChart.yearly[].earnings",
                year_key.as_deref(),
                currency.as_ref(),
                currency_issue.as_ref(),
                earnings,
                "earnings monetary value",
            )?;
            yearly.push(row);
        }
    }

    let mut quarterly = Vec::new();
    if let Some(financials_chart) = financials_chart
        && let Some(rows) = financials_chart.quarterly.optional_ref_field(
            &mut ctx,
            "earnings.financialsChart.quarterly",
            None,
            "quarterly",
        )?
    {
        for q in rows {
            let Some(period) = required_period_from_wire(
                &mut ctx,
                "earnings_quarter",
                q.date.as_ref().map(String::as_str),
                "date",
                &q.date,
            )?
            else {
                continue;
            };
            let period_key = q.date.as_ref().cloned();
            let revenue = q
                .revenue
                .optional_copied_field(
                    &mut ctx,
                    "financialsChart.quarterly[].revenue",
                    period_key.as_deref(),
                    "revenue",
                )?
                .and_then(|raw| raw.raw);
            let earnings = q
                .earnings
                .optional_copied_field(
                    &mut ctx,
                    "financialsChart.quarterly[].earnings",
                    period_key.as_deref(),
                    "earnings",
                )?
                .and_then(|raw| raw.raw);
            quarterly.push(EarningsQuarter {
                period,
                revenue: optional_money_decimal_with_currency_issue(
                    &mut ctx,
                    "financialsChart.quarterly[].revenue",
                    period_key.as_deref(),
                    currency.as_ref(),
                    currency_issue.as_ref(),
                    revenue,
                    "earnings monetary value",
                )?,
                earnings: optional_money_decimal_with_currency_issue(
                    &mut ctx,
                    "financialsChart.quarterly[].earnings",
                    period_key.as_deref(),
                    currency.as_ref(),
                    currency_issue.as_ref(),
                    earnings,
                    "earnings monetary value",
                )?,
            });
        }
    }

    let mut quarterly_eps = Vec::new();
    if let Some(earnings_chart) = earnings_chart
        && let Some(rows) = earnings_chart.quarterly.optional_ref_field(
            &mut ctx,
            "earnings.earningsChart.quarterly",
            None,
            "quarterly",
        )?
    {
        for q in rows {
            let Some(period) = required_period_from_wire(
                &mut ctx,
                "earnings_quarter_eps",
                q.date.as_ref().map(String::as_str),
                "date",
                &q.date,
            )?
            else {
                continue;
            };
            let period_key = q.date.as_ref().cloned();
            let actual = q
                .actual
                .optional_copied_field(
                    &mut ctx,
                    "earningsChart.quarterly[].actual",
                    period_key.as_deref(),
                    "actual",
                )?
                .and_then(|raw| raw.raw);
            let estimate = q
                .estimate
                .optional_copied_field(
                    &mut ctx,
                    "earningsChart.quarterly[].estimate",
                    period_key.as_deref(),
                    "estimate",
                )?
                .and_then(|raw| raw.raw);
            quarterly_eps.push(EarningsQuarterEps {
                period,
                actual: optional_price_f64_with_currency_issue(
                    &mut ctx,
                    "earningsChart.quarterly[].actual",
                    period_key.as_deref(),
                    currency.as_ref(),
                    currency_issue.as_ref(),
                    actual,
                    "earnings price value",
                )?,
                estimate: optional_price_f64_with_currency_issue(
                    &mut ctx,
                    "earningsChart.quarterly[].estimate",
                    period_key.as_deref(),
                    currency.as_ref(),
                    currency_issue.as_ref(),
                    estimate,
                    "earnings price value",
                )?,
            });
        }
    }

    Ok(ctx.finish(Earnings {
        yearly,
        quarterly,
        quarterly_eps,
    }))
}

pub(super) async fn calendar(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<YfResponse<super::Calendar>, YfError> {
    let body = fetch_modules_body(client, symbol, "calendarEvents", options).await?;
    let root = parse_modules(&body)?;
    map_calendar(&root, options.data_quality())
}

pub(super) fn calendar_from_quote_summary_raw(
    raw: &serde_json::value::RawValue,
    data_quality: DataQuality,
) -> Result<YfResponse<super::Calendar>, YfError> {
    let root: super::wire::V10Result<'_> =
        serde_json::from_str(raw.get()).map_err(YfError::json)?;
    map_calendar(&root, data_quality)
}

fn map_calendar(
    root: &super::wire::V10Result<'_>,
    data_quality: DataQuality,
) -> Result<YfResponse<super::Calendar>, YfError> {
    let mut ctx = ProjectionContext::new("calendar", data_quality);
    let Some(calendar_events) = module_ref(
        &mut ctx,
        "calendarEvents",
        "calendarEvents",
        &root.calendar_events,
    )?
    else {
        ctx.unavailable_feature("calendarEvents")?;
        return Ok(ctx.finish(super::Calendar {
            earnings_dates: Vec::new(),
            ex_dividend_date: None,
            dividend_payment_date: None,
        }));
    };

    let earnings_dates = calendar_earnings_dates(&mut ctx, &calendar_events.earnings)?;
    let ex_dividend_date = optional_calendar_date(
        &mut ctx,
        "calendarEvents.exDividendDate",
        "exDividendDate",
        &calendar_events.ex_dividend_date,
    )?;
    let dividend_payment_date = optional_calendar_date(
        &mut ctx,
        "calendarEvents.dividendDate",
        "dividendDate",
        &calendar_events.dividend_date,
    )?;

    Ok(ctx.finish(super::Calendar {
        earnings_dates,
        ex_dividend_date,
        dividend_payment_date,
    }))
}

fn calendar_earnings_dates(
    ctx: &mut ProjectionContext,
    earnings: &BorrowedWireValue<'_, super::wire::CalendarEarningsNode<'_>>,
) -> Result<Vec<DateTime<Utc>>, YfError> {
    let mut out = Vec::new();
    let Some(earnings) =
        earnings.optional_ref_field(ctx, "calendarEvents.earnings", None, "earnings")?
    else {
        return Ok(out);
    };
    let Some(dates) = earnings.earnings_date.optional_ref_field(
        ctx,
        "calendarEvents.earnings.earningsDate",
        None,
        "earningsDate",
    )?
    else {
        return Ok(out);
    };

    for (idx, date) in dates.iter().enumerate() {
        let key = Some(idx.to_string());
        if let Some(date) = required_timestamp(
            ctx,
            "calendar_earnings_date",
            key.as_deref(),
            "earningsDate",
            Some(*date),
        )? {
            out.push(date);
        }
    }
    Ok(out)
}

fn optional_calendar_date(
    ctx: &mut ProjectionContext,
    path: &'static str,
    field: &'static str,
    value: &WireValue<RawDate>,
) -> Result<Option<NaiveDate>, YfError> {
    let Some(value) = value.optional_ref_field(ctx, path, None, field)? else {
        return Ok(None);
    };
    let Some(raw) = value.raw else {
        ctx.omitted_present_field(path, None, ProjectionIssue::MissingRequiredField { field })?;
        return Ok(None);
    };
    match i64_to_date(raw) {
        Ok(date) => Ok(Some(date)),
        Err(err) => {
            ctx.omitted_present_field(
                path,
                None,
                ProjectionIssue::InvalidField {
                    field,
                    details: err.to_string(),
                },
            )?;
            Ok(None)
        }
    }
}

pub(super) async fn shares(
    client: &YfClient,
    symbol: &str,
    start: Option<chrono::DateTime<Utc>>,
    end: Option<chrono::DateTime<Utc>>,
    quarterly: bool,
    options: &CallOptions,
) -> Result<YfResponse<Vec<ShareCount>>, YfError> {
    let symbol = normalize_symbol(symbol)?;
    let mut ctx = ProjectionContext::new("shares", options.data_quality());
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
            &mut ctx,
            &type_key,
            values_json,
            &mut counts_by_date,
            |_| None,
            |_, count, _, shares, _| {
                *count = Some(shares);
                Ok(())
            },
        )?;
    }

    let counts = counts_by_date
        .into_iter()
        .filter_map(|(date, shares)| {
            Some(ShareCount {
                date,
                shares: shares?,
            })
        })
        .collect();
    Ok(ctx.finish(counts))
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
