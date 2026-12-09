//! Checks the fields for the planned analysis sections against the raw values in the
//! recorded fixtures: every value the fork builds is the observation Yahoo sent for that
//! data ID and `asOfDate`, with its sign and currency, and every field without an
//! observation stays missing.

use std::collections::{BTreeMap, BTreeSet};

use super::{Period, Statement, fork_rows};

/// `(field, data ID)`. A maturity schedule's parts are `<field>.<part>`.
const INCOME_FIELDS: &[(&str, &str)] = &[
    ("research_and_development", "EQWH1"),
    ("selling_general_and_administrative", "EQYWG"),
    ("interest_income", "EQTCY"),
    ("net_interest_income", "EQFK8"),
];

const BALANCE_FIELDS: &[(&str, &str)] = &[
    ("working_capital", "EQZSD"),
    ("tangible_book_value", "EQDS8"),
    ("invested_capital", "EQ4YW"),
    ("treasury_shares", "EQYA3"),
    ("debt_maturities.year_1", "EQGV8"),
    ("debt_maturities.year_2", "EQ5MV"),
    ("debt_maturities.year_3", "EQOUC"),
    ("debt_maturities.year_4", "EQDDR"),
    ("debt_maturities.year_5", "EQHP2"),
    ("debt_maturities.beyond", "EQH7L"),
    ("debt_maturities.total", "EQMWL"),
    ("operating_lease_maturities.year_1", "EQ253"),
    ("operating_lease_maturities.year_2", "EQ7H7"),
    ("operating_lease_maturities.year_3", "EQA37"),
    ("operating_lease_maturities.year_4", "EQ15C"),
    ("operating_lease_maturities.year_5", "EQ07R"),
    ("operating_lease_maturities.beyond", "EQ5WT"),
    ("operating_lease_maturities.total", "EQH7Q"),
];

const CASH_FLOW_FIELDS: &[(&str, &str)] = &[
    ("income_taxes_paid", "EQ2GM"),
    ("diluted_adjusted_funds_from_operations", "EQX6C"),
    ("diluted_adjusted_funds_from_operations_per_share", "EQR84"),
];

const SYMBOLS: [&str; 5] = ["GOOG", "JPM", "PGR", "NVO", "O"];

/// A statement, the periods it is recorded for, and its fields.
type StatementFields = (
    Statement,
    &'static [Period],
    &'static [(&'static str, &'static str)],
);

const STATEMENTS: [StatementFields; 3] = [
    (
        Statement::Income,
        &[Period::Annual, Period::Quarterly, Period::Trailing],
        INCOME_FIELDS,
    ),
    (
        Statement::Balance,
        &[Period::Annual, Period::Quarterly],
        BALANCE_FIELDS,
    ),
    (
        Statement::CashFlow,
        &[Period::Annual, Period::Quarterly, Period::Trailing],
        CASH_FLOW_FIELDS,
    ),
];

/// A value: its amount and, for money and prices, its currency.
type Value = (f64, Option<String>);

/// `(period, field)` → value.
type Values = BTreeMap<(String, String), Value>;

fn fixture_name(statement: Statement, period: Period) -> String {
    let endpoint = match statement {
        Statement::Income => "income_statement",
        Statement::Balance => "balance_sheet",
        Statement::CashFlow => "cash_flow",
    };
    let (prefix, _) = period_names(period);
    format!("timeseries_{endpoint}_{prefix}")
}

/// The fixture prefix and the data ID suffix of a period.
const fn period_names(period: Period) -> (&'static str, &'static str) {
    match period {
        Period::Annual => ("annual", "12M"),
        Period::Quarterly => ("quarterly", "3M"),
        Period::Trailing => ("trailing", "TTM"),
    }
}

/// Every observation with a value for the fields' data IDs in the recorded response. The value
/// is `restatedValue.raw`, or `reportedValue.raw` when that is null or absent.
fn recorded_values(body: &str, suffix: &str, fields: &[(&str, &str)]) -> Values {
    let body: serde_json::Value = serde_json::from_str(body).unwrap();
    let mut values = Values::new();
    for item in body["timeseries"]["result"].as_array().unwrap() {
        for &(field, data_id) in fields {
            let Some(observations) = item[format!("{data_id}_{suffix}")].as_array() else {
                continue;
            };
            for observation in observations {
                let raw = [&observation["restatedValue"], &observation["reportedValue"]]
                    .into_iter()
                    .find_map(|value| value["raw"].as_f64());
                if let Some(raw) = raw {
                    let date = observation["asOfDate"].as_str().unwrap().to_owned();
                    let currency = observation["currencyCode"].as_str().map(str::to_owned);
                    values.insert((date, field.to_owned()), (raw, currency));
                }
            }
        }
    }
    values
}

/// A built value: a number for share counts, `{amount, currency}` for money and prices.
fn built_value(value: &serde_json::Value) -> Value {
    match value {
        serde_json::Value::Number(number) => (number.as_f64().unwrap(), None),
        amount => (
            amount["amount"].as_str().unwrap().parse().unwrap(),
            Some(amount["currency"].as_str().unwrap().to_owned()),
        ),
    }
}

/// The fields' values in the rows the fork builds.
fn built_values(rows: &[serde_json::Value], fields: &[(&str, &str)]) -> Values {
    let mut values = Values::new();
    for row in rows {
        let period = row["period"].as_str().unwrap();
        for &(field, _) in fields {
            let value = field.split('.').fold(row, |value, key| &value[key]);
            if !value.is_null() {
                values.insert((period.to_owned(), field.to_owned()), built_value(value));
            }
        }
    }
    values
}

/// Share counts carry a `currencyCode` in the response but no currency once built.
fn without_share_count_currency(mut values: Values) -> Values {
    for ((_, field), (_, currency)) in &mut values {
        if field == "treasury_shares" {
            *currency = None;
        }
    }
    values
}

/// The fields' values in the rows the fork builds from the fixture for `symbol`, statement and
/// period, and the values recorded in that fixture: `(built, recorded)`.
pub(super) async fn built_and_recorded_values(
    symbol: &str,
    statement: Statement,
    period: Period,
    fields: &[(&str, &str)],
) -> (Values, Values) {
    let body = crate::common::fixture(&fixture_name(statement, period), symbol, "json");
    let mut recorded =
        without_share_count_currency(recorded_values(&body, period_names(period).1, fields));
    let rows = fork_rows(symbol, statement, period).await;
    // The trailing statements return only the newest row.
    if period == Period::Trailing {
        let periods: BTreeSet<&str> = rows
            .iter()
            .map(|row| row["period"].as_str().unwrap())
            .collect();
        recorded.retain(|(date, _), _| periods.contains(date.as_str()));
    }
    (built_values(&rows, fields), recorded)
}

#[tokio::test]
async fn planned_section_fields_are_the_recorded_values() {
    let mut checked_fields = BTreeSet::new();
    for symbol in SYMBOLS {
        for (statement, periods, fields) in STATEMENTS {
            for &period in periods {
                let (built, recorded) =
                    built_and_recorded_values(symbol, statement, period, fields).await;

                let name = fixture_name(statement, period);
                assert_eq!(built, recorded, "{name}_{symbol}");
                checked_fields.extend(recorded.into_keys().map(|(_, field)| field));
            }
        }
    }

    // Every field has a value in at least one fixture, so no comparison is between two
    // empty sets only.
    let all_fields: BTreeSet<String> = STATEMENTS
        .iter()
        .flat_map(|(_, _, fields)| fields.iter().map(|(field, _)| (*field).to_owned()))
        .collect();
    assert_eq!(checked_fields, all_fields);
}
