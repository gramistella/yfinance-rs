//! Checks that a bank's interest expense is the `InterestExpenseCostOfRevenue` (EQDM0) Yahoo
//! sent, because banks have no `InterestExpenseNetOfCapitalizedInterest` (EQC28) rows. JPM's
//! annual and trailing interest expense is checked against Tenable's cache in `jpm.rs`
//! instead.

use super::planned_fields::built_and_recorded_values;
use super::{Period, Statement};

#[tokio::test]
async fn bank_interest_expense_is_the_recorded_interest_expense_cost_of_revenue() {
    let fields = &[("interest_expense", "EQDM0")];
    for (symbol, period, name) in [
        ("HSBC", Period::Annual, "annual"),
        ("HSBC", Period::Quarterly, "quarterly"),
        ("HSBC", Period::Trailing, "trailing"),
        ("JPM", Period::Quarterly, "quarterly"),
    ] {
        let (built, recorded) =
            built_and_recorded_values(symbol, Statement::Income, period, fields).await;

        assert!(!recorded.is_empty(), "{symbol} {name} has EQDM0 rows");
        assert_eq!(built, recorded, "{symbol} {name}");
    }
}
