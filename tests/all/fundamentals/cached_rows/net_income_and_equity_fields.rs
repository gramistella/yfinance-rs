//! Checks net income including non-controlling interests, net income available to common
//! stockholders, minority interest, common stock equity and cash paid for acquisitions against
//! the raw values in the fixtures recorded by `live_net_income_and_equity_statements_for_record`
//! on 2026-12-13: every value the fork builds is the observation Yahoo sent for that data ID and
//! `asOfDate`, with its sign and currency, and every field without an observation stays
//! missing. DIS has minority interests, BAC preferred dividends and AVGO acquisitions; only
//! GOOG's income statements were re-recorded.

use std::collections::BTreeSet;

use super::planned_fields::built_and_recorded_values;
use super::{Period, Statement};

const INCOME_FIELDS: &[(&str, &str)] = &[
    ("net_income_including_noncontrolling_interests", "EQGH5"),
    ("net_income_common_stockholders", "EQUVT"),
];

const BALANCE_FIELDS: &[(&str, &str)] = &[
    ("minority_interest", "EQVX1"),
    ("common_stock_equity", "EQ1HC"),
];

const CASH_FLOW_FIELDS: &[(&str, &str)] = &[("purchase_of_business", "EQJ61")];

const ALL_PERIODS: &[Period] = &[Period::Annual, Period::Quarterly, Period::Trailing];

/// `(symbols, statement, periods, fields)`. The balance sheet has no TTM rows.
type StatementFields = (
    &'static [&'static str],
    Statement,
    &'static [Period],
    &'static [(&'static str, &'static str)],
);

const STATEMENTS: [StatementFields; 3] = [
    (
        &["DIS", "BAC", "AVGO", "GOOG"],
        Statement::Income,
        ALL_PERIODS,
        INCOME_FIELDS,
    ),
    (
        &["DIS", "BAC", "AVGO"],
        Statement::Balance,
        &[Period::Annual, Period::Quarterly],
        BALANCE_FIELDS,
    ),
    (
        &["DIS", "BAC", "AVGO"],
        Statement::CashFlow,
        ALL_PERIODS,
        CASH_FLOW_FIELDS,
    ),
];

#[tokio::test]
async fn net_income_and_equity_fields_are_the_recorded_values() {
    let mut checked_fields = BTreeSet::new();
    for (symbols, statement, periods, fields) in STATEMENTS {
        for &symbol in symbols {
            for &period in periods {
                let (built, recorded) =
                    built_and_recorded_values(symbol, statement, period, fields).await;

                assert_eq!(built, recorded, "{symbol}");
                checked_fields.extend(recorded.into_keys().map(|(_, field)| field));
            }
        }
    }

    // Every field has a value in at least one fixture, so no comparison is between two
    // empty sets only.
    let all_fields: BTreeSet<String> = STATEMENTS
        .iter()
        .flat_map(|(_, _, _, fields)| fields.iter().map(|(field, _)| (*field).to_owned()))
        .collect();
    assert_eq!(checked_fields, all_fields);
}

/// The annual value the fork builds for `field`, in USD.
async fn annual_usd(
    symbol: &str,
    statement: Statement,
    field: (&str, &str),
    date: &str,
) -> Option<f64> {
    let (built, _) = built_and_recorded_values(symbol, statement, Period::Annual, &[field]).await;
    built
        .get(&(date.to_owned(), field.0.to_owned()))
        .map(|(amount, currency)| {
            assert_eq!(currency.as_deref(), Some("USD"), "{symbol} {date}");
            *amount
        })
}

#[tokio::test]
async fn avgo_purchase_of_business_is_negative_and_zero_without_acquisitions() {
    let field = CASH_FLOW_FIELDS[0];
    for (date, expected) in [
        ("2022-10-31", -246_000_000.0),
        ("2023-10-31", -53_000_000.0),
        ("2024-10-31", -25_978_000_000.0),
        // A year without acquisitions comes back as zero, not as a missing row.
        ("2025-10-31", 0.0),
    ] {
        assert_eq!(
            annual_usd("AVGO", Statement::CashFlow, field, date).await,
            Some(expected),
            "{date}"
        );
    }
}

#[tokio::test]
async fn dis_net_income_including_noncontrolling_interests_is_before_minority_interests() {
    let date = "2025-09-30";
    assert_eq!(
        annual_usd("DIS", Statement::Income, INCOME_FIELDS[0], date).await,
        Some(13_431_000_000.0)
    );
    // Net income available to common stockholders (EQUVT), after $1.027B of minority
    // interests. DIS has no preferred stock, so it equals Yahoo's net income (EQ7WE).
    assert_eq!(
        annual_usd("DIS", Statement::Income, INCOME_FIELDS[1], date).await,
        Some(12_404_000_000.0)
    );
}

#[tokio::test]
async fn bac_common_figures_leave_out_preferred_stock() {
    let date = "2025-12-31";
    assert_eq!(
        annual_usd("BAC", Statement::Income, INCOME_FIELDS[1], date).await,
        Some(29_055_000_000.0)
    );
    assert_eq!(
        annual_usd("BAC", Statement::Balance, BALANCE_FIELDS[1], date).await,
        Some(277_251_000_000.0)
    );
}

#[tokio::test]
async fn bac_has_no_minority_interest() {
    for period in [Period::Annual, Period::Quarterly] {
        let (built, recorded) =
            built_and_recorded_values("BAC", Statement::Balance, period, &[BALANCE_FIELDS[0]])
                .await;
        assert!(recorded.is_empty());
        assert!(built.is_empty());
    }
}

#[tokio::test]
async fn goog_annual_net_income_including_noncontrolling_interests_equals_common_net_income() {
    let (built, _) =
        built_and_recorded_values("GOOG", Statement::Income, Period::Annual, INCOME_FIELDS).await;
    let field_values = |field: &str| {
        built
            .iter()
            .filter(|((_, built_field), _)| built_field == field)
            .map(|((date, _), value)| (date.clone(), value.clone()))
            .collect::<Vec<_>>()
    };

    let including = field_values(INCOME_FIELDS[0].0);
    assert_eq!(including.len(), 4);
    assert_eq!(including, field_values(INCOME_FIELDS[1].0));
}
