//! Checks the rows the fork builds from recorded fixtures against the rows Tenable cached
//! before the fork moved to Yahoo's Morningstar data IDs. Each case lists every way its
//! rows differ from the cache, and why. Record the fixtures with
//! `live_cached_rows_statements_for_record`. The fields for the planned analysis sections,
//! which the cache doesn't have, are checked against the fixtures' raw values in
//! `planned_fields.rs` instead, and so is the interest expense of banks without cached rows,
//! in `bank_interest_expense.rs`. So are the net income, equity and acquisition fields the
//! cache lacks too, in `net_income_and_equity_fields.rs`.

use std::collections::BTreeMap;

use httpmock::Method::GET;
use httpmock::MockServer;
use url::Url;
use yfinance_rs::{Ticker, YfClient};

#[path = "cached_rows/bank_interest_expense.rs"]
mod bank_interest_expense;
#[path = "cached_rows/goog.rs"]
mod goog;
#[path = "cached_rows/jpm.rs"]
mod jpm;
#[path = "cached_rows/net_income_and_equity_fields.rs"]
mod net_income_and_equity_fields;
#[path = "cached_rows/nvo.rs"]
mod nvo;
#[path = "cached_rows/pgr.rs"]
mod pgr;
#[path = "cached_rows/planned_fields.rs"]
mod planned_fields;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Statement {
    Income,
    Balance,
    CashFlow,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Period {
    Annual,
    Quarterly,
    Trailing,
}

/// A statement row: its period and every field that has a value.
struct Row {
    period: &'static str,
    values: &'static [(&'static str, &'static str)],
}

struct Case {
    symbol: &'static str,
    statement: Statement,
    period: Period,
    /// The currency of every money value.
    currency: &'static str,
    /// The cached rows, with the signs they were cached with.
    cached: &'static [Row],
    /// `(period, field, value)` the fork now builds in place of the cached value, where
    /// `None` means the field is now missing.
    changes: &'static [(&'static str, &'static str, Option<&'static str>)],
    /// Rows for periods the cache doesn't have.
    added_rows: &'static [Row],
    /// Cached periods the fork builds no row for.
    dropped_periods: &'static [&'static str],
}

/// The fields for the planned analysis sections, left out of the comparison with the cache.
const PLANNED_SECTION_FIELDS: [&str; 18] = [
    "research_and_development",
    "selling_general_and_administrative",
    "interest_income",
    "net_interest_income",
    "working_capital",
    "tangible_book_value",
    "invested_capital",
    "treasury_shares",
    "debt_maturities",
    "operating_lease_maturities",
    "income_taxes_paid",
    "diluted_adjusted_funds_from_operations",
    "diluted_adjusted_funds_from_operations_per_share",
    "net_income_including_noncontrolling_interests",
    "net_income_common_stockholders",
    "minority_interest",
    "common_stock_equity",
    "purchase_of_business",
];

/// Income statement expenses that the fork now reads from data IDs. Yahoo sends them
/// negative and the fork passes them through, while the cache has Yahoo's old positive
/// values.
const NEGATIVE_EXPENSES: [&str; 3] = ["cost_of_revenue", "income_tax_expense", "interest_expense"];

/// The cash flow case for an income case's symbol and period. The fork reads the income
/// statement's D&A from the cash flow statement's data ID and negates it, so it is the cash
/// flow case's expected D&A, negated: the cached figure, or the case's change where the cache
/// has none.
fn cash_flow_case(case: &Case) -> &'static Case {
    match (case.symbol, case.period) {
        ("GOOG", Period::Annual) => &goog::CASH_FLOW_ANNUAL,
        ("GOOG", Period::Quarterly) => &goog::CASH_FLOW_QUARTERLY,
        ("GOOG", Period::Trailing) => &goog::CASH_FLOW_TRAILING,
        ("JPM", Period::Annual) => &jpm::CASH_FLOW_ANNUAL,
        ("JPM", Period::Trailing) => &jpm::CASH_FLOW_TRAILING,
        ("PGR", Period::Annual) => &pgr::CASH_FLOW_ANNUAL,
        ("PGR", Period::Quarterly) => &pgr::CASH_FLOW_QUARTERLY,
        ("PGR", Period::Trailing) => &pgr::CASH_FLOW_TRAILING,
        ("NVO", Period::Annual) => &nvo::CASH_FLOW_ANNUAL,
        ("NVO", Period::Quarterly) => &nvo::CASH_FLOW_QUARTERLY,
        ("NVO", Period::Trailing) => &nvo::CASH_FLOW_TRAILING,
        (symbol, _) => panic!("no cash flow case for {symbol}"),
    }
}

/// Replaces each income row's cached D&A with the cash flow case's D&A, negated.
fn set_income_da_from_cash_flow(case: &Case, rows: &mut [(String, Values)]) {
    let field = "depreciation_and_amortization";
    let cash_flow_rows = expected_rows(cash_flow_case(case));
    for (period, values) in rows {
        values.remove(field);
        let cash_flow_da = cash_flow_rows
            .iter()
            .find(|(cash_flow_period, _)| cash_flow_period == period)
            .and_then(|(_, cash_flow_values)| cash_flow_values.get(field));
        if let Some(value) = cash_flow_da {
            values.insert(field.to_owned(), negated(value));
        }
    }
}

type Values = BTreeMap<String, String>;

fn values(row: &Row) -> Values {
    row.values
        .iter()
        .map(|&(field, value)| (field.to_owned(), value.to_owned()))
        .collect()
}

fn negated(value: &str) -> String {
    value
        .strip_prefix('-')
        .map_or_else(|| format!("-{value}"), str::to_owned)
}

/// The rows the fork should build, newest first.
fn expected_rows(case: &Case) -> Vec<(String, Values)> {
    let mut rows: Vec<(String, Values)> = case
        .cached
        .iter()
        .filter(|row| !case.dropped_periods.contains(&row.period))
        .map(|row| {
            let mut values = values(row);
            if case.statement == Statement::Income {
                for field in NEGATIVE_EXPENSES {
                    if let Some(value) = values.get_mut(field) {
                        *value = negated(value);
                    }
                }
            }
            (row.period.to_owned(), values)
        })
        .collect();
    if case.statement == Statement::Income {
        set_income_da_from_cash_flow(case, &mut rows);
    }

    for &(period, field, value) in case.changes {
        let (_, values) = rows
            .iter_mut()
            .find(|(row_period, _)| row_period == period)
            .unwrap_or_else(|| panic!("change for {period}, which has no cached row"));
        match value {
            Some(value) => values.insert(field.to_owned(), value.to_owned()),
            None => values.remove(field),
        };
    }

    rows.extend(
        case.added_rows
            .iter()
            .map(|row| (row.period.to_owned(), values(row))),
    );
    rows.sort_by(|(a, _), (b, _)| b.cmp(a));
    rows
}

/// The rows the fork builds from the case's fixture, in the order it returns them, without the
/// planned-section fields. Rows that hold only those fields are left out.
async fn actual_rows(case: &Case) -> Vec<(String, Values)> {
    let rows = fork_rows(case.symbol, case.statement, case.period).await;
    rows.iter()
        .map(|row| {
            let mut values = Values::new();
            let mut period = None;
            for (field, value) in row.as_object().expect("a row serializes to an object") {
                if PLANNED_SECTION_FIELDS.contains(&field.as_str()) {
                    continue;
                }
                match value {
                    serde_json::Value::Null => {}
                    serde_json::Value::String(text) if field == "period" => {
                        period = Some(text.clone());
                    }
                    serde_json::Value::Object(money) => {
                        assert_eq!(money["currency"], case.currency, "{field}");
                        let amount = money["amount"].as_str().expect("money amount");
                        values.insert(field.clone(), amount.to_owned());
                    }
                    serde_json::Value::String(text) => {
                        values.insert(field.clone(), text.clone());
                    }
                    other => {
                        values.insert(field.clone(), other.to_string());
                    }
                }
            }
            (period.expect("row period"), values)
        })
        .filter(|(_, values)| !values.is_empty())
        .collect()
}

/// The rows the fork builds from the fixture for `symbol`, statement and period, serialized.
async fn fork_rows(symbol: &str, statement: Statement, period: Period) -> Vec<serde_json::Value> {
    let endpoint = match statement {
        Statement::Income => "income_statement",
        Statement::Balance => "balance_sheet",
        Statement::CashFlow => "cash_flow",
    };
    let prefix = match period {
        Period::Annual => "annual",
        Period::Quarterly => "quarterly",
        Period::Trailing => "trailing",
    };
    let body = crate::common::fixture(&format!("timeseries_{endpoint}_{prefix}"), symbol, "json");
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{symbol}"
            ))
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(&body);
    });
    let client = YfClient::builder()
        .base_timeseries(
            Url::parse(&format!(
                "{}/ws/fundamentals-timeseries/v1/finance/timeseries/",
                server.base_url()
            ))
            .unwrap(),
        )
        ._preauth("cookie", "crumb")
        .build()
        .unwrap();
    let ticker = Ticker::new(&client, symbol);

    let rows = match (statement, period) {
        (Statement::Income, Period::Annual) => serialized(ticker.income_stmt(None).await),
        (Statement::Income, Period::Quarterly) => {
            serialized(ticker.quarterly_income_stmt(None).await)
        }
        (Statement::Income, Period::Trailing) => {
            serialized(ticker.ttm_income_stmt().await.map(Vec::from_iter))
        }
        (Statement::Balance, Period::Annual) => serialized(ticker.balance_sheet(None).await),
        (Statement::Balance, Period::Quarterly) => {
            serialized(ticker.quarterly_balance_sheet(None).await)
        }
        (Statement::Balance, Period::Trailing) => unreachable!("no trailing balance sheet"),
        (Statement::CashFlow, Period::Annual) => serialized(ticker.cashflow(None).await),
        (Statement::CashFlow, Period::Quarterly) => {
            serialized(ticker.quarterly_cashflow(None).await)
        }
        (Statement::CashFlow, Period::Trailing) => {
            serialized(ticker.ttm_cashflow().await.map(Vec::from_iter))
        }
    };
    mock.assert();
    rows
}

fn serialized<T: serde::Serialize>(
    rows: Result<Vec<T>, yfinance_rs::core::YfError>,
) -> Vec<serde_json::Value> {
    rows.unwrap()
        .iter()
        .map(|row| serde_json::to_value(row).unwrap())
        .collect()
}

async fn assert_matches_cache(case: &Case) {
    assert_eq!(actual_rows(case).await, expected_rows(case));
}

macro_rules! cached_row_tests {
    ($($name:ident => $case:path),* $(,)?) => {
        $(
            #[tokio::test]
            async fn $name() {
                assert_matches_cache(&$case).await;
            }
        )*
    };
}

// Tenable cached no quarterly income statement or cash flow for JPM.
cached_row_tests! {
    goog_income_annual => goog::INCOME_ANNUAL,
    goog_income_quarterly => goog::INCOME_QUARTERLY,
    goog_income_trailing => goog::INCOME_TRAILING,
    goog_balance_annual => goog::BALANCE_ANNUAL,
    goog_balance_quarterly => goog::BALANCE_QUARTERLY,
    goog_cash_flow_annual => goog::CASH_FLOW_ANNUAL,
    goog_cash_flow_quarterly => goog::CASH_FLOW_QUARTERLY,
    goog_cash_flow_trailing => goog::CASH_FLOW_TRAILING,
    jpm_income_annual => jpm::INCOME_ANNUAL,
    jpm_income_trailing => jpm::INCOME_TRAILING,
    jpm_balance_annual => jpm::BALANCE_ANNUAL,
    jpm_balance_quarterly => jpm::BALANCE_QUARTERLY,
    jpm_cash_flow_annual => jpm::CASH_FLOW_ANNUAL,
    jpm_cash_flow_trailing => jpm::CASH_FLOW_TRAILING,
    pgr_income_annual => pgr::INCOME_ANNUAL,
    pgr_income_quarterly => pgr::INCOME_QUARTERLY,
    pgr_income_trailing => pgr::INCOME_TRAILING,
    pgr_balance_annual => pgr::BALANCE_ANNUAL,
    pgr_balance_quarterly => pgr::BALANCE_QUARTERLY,
    pgr_cash_flow_annual => pgr::CASH_FLOW_ANNUAL,
    pgr_cash_flow_quarterly => pgr::CASH_FLOW_QUARTERLY,
    pgr_cash_flow_trailing => pgr::CASH_FLOW_TRAILING,
    nvo_income_annual => nvo::INCOME_ANNUAL,
    nvo_income_quarterly => nvo::INCOME_QUARTERLY,
    nvo_income_trailing => nvo::INCOME_TRAILING,
    nvo_balance_annual => nvo::BALANCE_ANNUAL,
    nvo_balance_quarterly => nvo::BALANCE_QUARTERLY,
    nvo_cash_flow_annual => nvo::CASH_FLOW_ANNUAL,
    nvo_cash_flow_quarterly => nvo::CASH_FLOW_QUARTERLY,
    nvo_cash_flow_trailing => nvo::CASH_FLOW_TRAILING,
}

/// LEN's fiscal year ends in November.
async fn len_annual_rows(statement: Statement) -> Vec<(String, Values)> {
    let case = Case {
        symbol: "LEN",
        statement,
        period: Period::Annual,
        currency: "USD",
        cached: &[],
        changes: &[],
        added_rows: &[],
        dropped_periods: &[],
    };
    actual_rows(&case).await
}

fn assert_four_fiscal_years_with(rows: &[(String, Values)], fields: &[&str]) {
    let periods: Vec<&str> = rows.iter().map(|(period, _)| period.as_str()).collect();
    assert_eq!(
        periods,
        ["2025-11-30", "2024-11-30", "2023-11-30", "2022-11-30"]
    );
    for (period, values) in rows {
        for field in fields {
            assert!(values.contains_key(*field), "{field} for {period}");
        }
    }
}

/// Tenable cached LEN after Yahoo stopped sending the old revenue and diluted share types,
/// so its cache has neither.
#[tokio::test]
async fn len_has_the_income_statement_data_id_fields_for_four_fiscal_years() {
    let rows = len_annual_rows(Statement::Income).await;

    assert_four_fiscal_years_with(
        &rows,
        &[
            "total_revenue",
            "diluted_average_shares",
            "ebit",
            "net_income_from_continuing_operations",
            "depreciation_and_amortization",
            "total_unusual_items",
            "tax_effect_of_unusual_items",
            "stock_based_compensation",
            "tax_rate",
        ],
    );
}

/// LEN has no `CurrentDebt` (EQJGY) or `OtherIntangibleAssets` (EQ01L) rows, so those two stay
/// missing.
#[tokio::test]
async fn len_has_the_balance_sheet_data_id_fields_for_four_fiscal_years() {
    let rows = len_annual_rows(Statement::Balance).await;

    assert_four_fiscal_years_with(
        &rows,
        &["shares_outstanding", "total_debt", "cash", "goodwill"],
    );
}

#[tokio::test]
async fn len_has_cash_flow_net_income_for_four_fiscal_years() {
    let rows = len_annual_rows(Statement::CashFlow).await;

    assert_four_fiscal_years_with(&rows, &["net_income"]);
}
