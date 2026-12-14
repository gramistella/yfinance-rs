//! PGR's statement rows as Tenable cached them on 2026-12-06, and how the rows the fork
//! builds from the recorded fixtures differ.

use super::{Case, Period, Row, Statement};

pub(super) const INCOME_ANNUAL: Case = Case {
    symbol: "PGR",
    statement: Statement::Income,
    period: Period::Annual,
    currency: "USD",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("total_revenue", "87637000000"),
                ("interest_expense", "278000000"),
                ("income_tax_expense", "2915000000"),
                ("depreciation_and_amortization", "313000000"),
                ("net_income_from_continuing_operations", "11308000000"),
                ("net_income", "11308000000"),
                ("normalized_net_income", "11308000000"),
                ("diluted_average_shares", "588100000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("total_revenue", "75343000000"),
                ("interest_expense", "279000000"),
                ("income_tax_expense", "2233000000"),
                ("depreciation_and_amortization", "284000000"),
                ("net_income_from_continuing_operations", "8480000000"),
                ("net_income", "8480000000"),
                ("normalized_net_income", "8480000000"),
                ("diluted_average_shares", "587700000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("total_revenue", "62083000000"),
                ("interest_expense", "268000000"),
                ("income_tax_expense", "1001000000"),
                ("depreciation_and_amortization", "285000000"),
                ("net_income_from_continuing_operations", "3903000000"),
                ("net_income", "3903000000"),
                ("normalized_net_income", "3903000000"),
                ("diluted_average_shares", "587500000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("total_revenue", "49587000000"),
                ("interest_expense", "244000000"),
                ("income_tax_expense", "200000000"),
                ("depreciation_and_amortization", "306000000"),
                ("net_income_from_continuing_operations", "722000000"),
                ("net_income", "722000000"),
                ("normalized_net_income", "897500000"),
                ("diluted_average_shares", "587100000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field. Morningstar's EBIT
        // (EQQWX).
        ("2025-12-31", "ebit", Some("14501000000")),
        ("2024-12-31", "ebit", Some("10992000000")),
        ("2023-12-31", "ebit", Some("5172000000")),
        ("2022-12-31", "ebit", Some("1166000000")),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2025-12-31", "normalized_net_income", Some("11426400000")),
        ("2024-12-31", "normalized_net_income", Some("8586650000")),
        ("2023-12-31", "normalized_net_income", Some("4028600000")),
        ("2022-12-31", "normalized_net_income", Some("1042160000")),
        // Not in the cache, which predates these fields.
        ("2025-12-31", "total_unusual_items", Some("148000000")),
        ("2024-12-31", "total_unusual_items", Some("135000000")),
        ("2023-12-31", "total_unusual_items", Some("157000000")),
        ("2022-12-31", "total_unusual_items", Some("347000000")),
        (
            "2025-12-31",
            "tax_effect_of_unusual_items",
            Some("29600000"),
        ),
        (
            "2024-12-31",
            "tax_effect_of_unusual_items",
            Some("28350000"),
        ),
        (
            "2023-12-31",
            "tax_effect_of_unusual_items",
            Some("31400000"),
        ),
        (
            "2022-12-31",
            "tax_effect_of_unusual_items",
            Some("26840000"),
        ),
        ("2025-12-31", "stock_based_compensation", Some("132000000")),
        ("2024-12-31", "stock_based_compensation", Some("122000000")),
        ("2023-12-31", "stock_based_compensation", Some("121000000")),
        ("2022-12-31", "stock_based_compensation", Some("123000000")),
        ("2025-12-31", "tax_rate", Some("0.2")),
        ("2024-12-31", "tax_rate", Some("0.21")),
        ("2023-12-31", "tax_rate", Some("0.2")),
        ("2022-12-31", "tax_rate", Some("0.22")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const INCOME_QUARTERLY: Case = Case {
    symbol: "PGR",
    statement: Statement::Income,
    period: Period::Quarterly,
    currency: "USD",
    cached: &[
        Row {
            period: "2026-09-30",
            values: &[
                ("total_revenue", "23182000000"),
                ("interest_expense", "87000000"),
                ("income_tax_expense", "694000000"),
                ("depreciation_and_amortization", "97000000"),
                ("net_income_from_continuing_operations", "2542000000"),
                ("net_income", "2542000000"),
                ("normalized_net_income", "2542000000"),
                ("diluted_average_shares", "582200000"),
            ],
        },
        Row {
            period: "2026-06-30",
            values: &[
                ("total_revenue", "23599000000"),
                ("interest_expense", "88000000"),
                ("income_tax_expense", "898000000"),
                ("depreciation_and_amortization", "82000000"),
                ("net_income_from_continuing_operations", "3311000000"),
                ("net_income", "3311000000"),
                ("normalized_net_income", "3311000000"),
                ("diluted_average_shares", "584200000"),
            ],
        },
        Row {
            period: "2026-03-31",
            values: &[
                ("total_revenue", "22180000000"),
                ("interest_expense", "70000000"),
                ("income_tax_expense", "748000000"),
                ("depreciation_and_amortization", "75000000"),
                ("net_income_from_continuing_operations", "2818000000"),
                ("net_income", "2818000000"),
                ("normalized_net_income", "2818000000"),
                ("diluted_average_shares", "586900000"),
            ],
        },
        Row {
            period: "2025-12-31",
            values: &[
                ("total_revenue", "22738000000"),
                ("interest_expense", "69000000"),
                ("income_tax_expense", "731000000"),
                ("depreciation_and_amortization", "83000000"),
                ("net_income_from_continuing_operations", "2951000000"),
                ("net_income", "2951000000"),
                ("normalized_net_income", "2951000000"),
            ],
        },
        Row {
            period: "2025-09-30",
            values: &[
                ("total_revenue", "22502000000"),
                ("interest_expense", "70000000"),
                ("income_tax_expense", "708000000"),
                ("depreciation_and_amortization", "81000000"),
                ("net_income_from_continuing_operations", "2615000000"),
                ("net_income", "2615000000"),
                ("normalized_net_income", "2615000000"),
                ("diluted_average_shares", "588200000"),
            ],
        },
        Row {
            period: "2025-06-30",
            values: &[("diluted_average_shares", "587800000")],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field. Morningstar's EBIT
        // (EQQWX).
        ("2026-09-30", "ebit", Some("3323000000")),
        ("2026-06-30", "ebit", Some("4297000000")),
        ("2026-03-31", "ebit", Some("3636000000")),
        ("2025-12-31", "ebit", Some("3751000000")),
        ("2025-09-30", "ebit", Some("3393000000")),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2026-09-30", "normalized_net_income", Some("2578156000")),
        ("2026-06-30", "normalized_net_income", Some("3338545000")),
        ("2026-03-31", "normalized_net_income", Some("2833010000")),
        ("2025-12-31", "normalized_net_income", Some("2995882152")),
        ("2025-09-30", "normalized_net_income", Some("2648841000")),
        // The old DilutedAverageShares had no value for this quarter. EQAFC has one.
        ("2025-12-31", "diluted_average_shares", Some("588100000")),
        // Not in the cache, which predates these fields.
        ("2026-09-30", "total_unusual_items", Some("46000000")),
        ("2026-06-30", "total_unusual_items", Some("35000000")),
        ("2026-03-31", "total_unusual_items", Some("19000000")),
        ("2025-12-31", "total_unusual_items", Some("56000000")),
        ("2025-09-30", "total_unusual_items", Some("43000000")),
        ("2026-09-30", "tax_effect_of_unusual_items", Some("9844000")),
        ("2026-06-30", "tax_effect_of_unusual_items", Some("7455000")),
        ("2026-03-31", "tax_effect_of_unusual_items", Some("3990000")),
        (
            "2025-12-31",
            "tax_effect_of_unusual_items",
            Some("11117848"),
        ),
        ("2025-09-30", "tax_effect_of_unusual_items", Some("9159000")),
        ("2026-09-30", "stock_based_compensation", Some("43000000")),
        ("2026-06-30", "stock_based_compensation", Some("36000000")),
        ("2026-03-31", "stock_based_compensation", Some("16000000")),
        ("2025-12-31", "stock_based_compensation", Some("42000000")),
        ("2025-09-30", "stock_based_compensation", Some("42000000")),
        ("2026-09-30", "tax_rate", Some("0.214")),
        ("2026-06-30", "tax_rate", Some("0.213")),
        ("2026-03-31", "tax_rate", Some("0.21")),
        ("2025-12-31", "tax_rate", Some("0.198533")),
        ("2025-09-30", "tax_rate", Some("0.213")),
    ],
    added_rows: &[],
    dropped_periods: &[
        // Only the old DilutedAverageShares had this quarter. EQAFC has no row for it.
        "2025-06-30",
    ],
};

pub(super) const INCOME_TRAILING: Case = Case {
    symbol: "PGR",
    statement: Statement::Income,
    period: Period::Trailing,
    currency: "USD",
    cached: &[Row {
        period: "2026-09-30",
        values: &[
            ("total_revenue", "91699000000"),
            ("interest_expense", "314000000"),
            ("income_tax_expense", "3071000000"),
            ("depreciation_and_amortization", "337000000"),
            ("net_income_from_continuing_operations", "11622000000"),
            ("net_income", "11622000000"),
            ("normalized_net_income", "11622000000"),
            ("diluted_average_shares", "585475000"),
        ],
    }],
    changes: &[
        // Not in the cache, which predates the fork mapping this field. Morningstar's EBIT
        // (EQQWX).
        ("2026-09-30", "ebit", Some("15007000000")),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2026-09-30", "normalized_net_income", Some("11745394284")),
        // Not in the cache, which predates these fields.
        ("2026-09-30", "total_unusual_items", Some("156000000")),
        (
            "2026-09-30",
            "tax_effect_of_unusual_items",
            Some("32605716"),
        ),
        ("2026-09-30", "stock_based_compensation", Some("137000000")),
        ("2026-09-30", "tax_rate", Some("0.209011")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const BALANCE_ANNUAL: Case = Case {
    symbol: "PGR",
    statement: Statement::Balance,
    period: Period::Annual,
    currency: "USD",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("total_assets", "123039000000"),
                ("total_liabilities", "92716000000"),
                ("total_equity", "30323000000"),
                ("cash", "125000000"),
                ("long_term_debt", "6897000000"),
                ("shares_outstanding", "586100000"),
                ("accounts_receivable", "19445000000"),
                ("net_property_plant_equipment", "783000000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("total_assets", "105745000000"),
                ("total_liabilities", "80154000000"),
                ("total_equity", "25591000000"),
                ("cash", "143000000"),
                ("long_term_debt", "6893000000"),
                ("shares_outstanding", "586000000"),
                ("accounts_receivable", "19134000000"),
                ("net_property_plant_equipment", "790000000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("total_assets", "88691000000"),
                ("total_liabilities", "68414000000"),
                ("total_equity", "20277000000"),
                ("cash", "85000000"),
                ("long_term_debt", "6889000000"),
                ("shares_outstanding", "585300000"),
                ("accounts_receivable", "17052000000"),
                ("net_property_plant_equipment", "881000000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("total_assets", "75465000000"),
                ("total_liabilities", "59574000000"),
                ("total_equity", "15891000000"),
                ("cash", "203500000"),
                ("long_term_debt", "6388300000"),
                ("shares_outstanding", "584900000"),
                ("accounts_receivable", "16249000000"),
                ("accounts_payable", "5532800000"),
                ("net_property_plant_equipment", "1034000000"),
                ("goodwill", "227900000"),
                ("intangible_assets", "86300000"),
            ],
        },
        Row {
            period: "2021-12-31",
            values: &[
                ("accounts_payable", "6069100000"),
                ("goodwill", "452700000"),
                ("intangible_assets", "117300000"),
            ],
        },
    ],
    changes: &[
        // LongTermDebt (EQW4W) has no rows for this period.
        ("2025-12-31", "long_term_debt", None),
        ("2024-12-31", "long_term_debt", None),
        ("2023-12-31", "long_term_debt", None),
        ("2022-12-31", "long_term_debt", None),
        // Not in the cache, which predates the fork mapping this field.
        // DebtAndCapitalLeaseObligations (EQIPG) equals the old TotalDebt the fork read on
        // 2026-12-09.
        ("2025-12-31", "total_debt", Some("6897000000")),
        ("2024-12-31", "total_debt", Some("6893000000")),
        ("2023-12-31", "total_debt", Some("6889000000")),
        ("2022-12-31", "total_debt", Some("6388300000")),
        // TradeAccountsPayableCurrent (EQNFD) has no rows for this period.
        ("2022-12-31", "accounts_payable", None),
        ("2021-12-31", "accounts_payable", None),
        // OtherIntangibleAssets (EQ01L) is a different figure, accepted as Morningstar's.
        ("2022-12-31", "intangible_assets", Some("159200000")),
        ("2021-12-31", "intangible_assets", Some("415400000")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const BALANCE_QUARTERLY: Case = Case {
    symbol: "PGR",
    statement: Statement::Balance,
    period: Period::Quarterly,
    currency: "USD",
    cached: &[
        Row {
            period: "2026-09-30",
            values: &[
                ("total_assets", "127744000000"),
                ("total_liabilities", "93259000000"),
                ("total_equity", "34485000000"),
                ("cash", "141000000"),
                ("long_term_debt", "7389000000"),
                ("shares_outstanding", "579500000"),
                ("accounts_receivable", "21212000000"),
                ("net_property_plant_equipment", "924000000"),
                ("current_debt", "1000000000"),
            ],
        },
        Row {
            period: "2026-06-30",
            values: &[
                ("total_assets", "124925000000"),
                ("total_liabilities", "90592000000"),
                ("total_equity", "34333000000"),
                ("cash", "178000000"),
                ("long_term_debt", "7387000000"),
                ("shares_outstanding", "581400000"),
                ("accounts_receivable", "21025000000"),
                ("net_property_plant_equipment", "922000000"),
                ("current_debt", "1000000000"),
            ],
        },
        Row {
            period: "2026-03-31",
            values: &[
                ("total_assets", "122209000000"),
                ("total_liabilities", "90170000000"),
                ("total_equity", "32039000000"),
                ("cash", "162000000"),
                ("long_term_debt", "8386000000"),
                ("shares_outstanding", "584400000"),
                ("accounts_receivable", "21617000000"),
                ("net_property_plant_equipment", "792000000"),
            ],
        },
        Row {
            period: "2025-12-31",
            values: &[
                ("total_assets", "123039000000"),
                ("total_liabilities", "92716000000"),
                ("total_equity", "30323000000"),
                ("cash", "125000000"),
                ("long_term_debt", "6897000000"),
                ("shares_outstanding", "586100000"),
                ("accounts_receivable", "19445000000"),
                ("net_property_plant_equipment", "783000000"),
            ],
        },
        Row {
            period: "2025-09-30",
            values: &[
                ("total_assets", "121535000000"),
                ("total_liabilities", "86090000000"),
                ("total_equity", "35445000000"),
                ("cash", "173000000"),
                ("long_term_debt", "6896000000"),
                ("shares_outstanding", "586400000"),
                ("accounts_receivable", "20626000000"),
                ("net_property_plant_equipment", "790000000"),
            ],
        },
    ],
    changes: &[
        // LongTermDebt (EQW4W) has no rows for this period.
        ("2026-09-30", "long_term_debt", None),
        ("2026-06-30", "long_term_debt", None),
        ("2026-03-31", "long_term_debt", None),
        ("2025-12-31", "long_term_debt", None),
        ("2025-09-30", "long_term_debt", None),
        // Not in the cache, which predates the fork mapping this field.
        // DebtAndCapitalLeaseObligations (EQIPG) equals the old TotalDebt the fork read on
        // 2026-12-09.
        ("2026-09-30", "total_debt", Some("8389000000")),
        ("2026-06-30", "total_debt", Some("8387000000")),
        ("2026-03-31", "total_debt", Some("8386000000")),
        ("2025-12-31", "total_debt", Some("6897000000")),
        ("2025-09-30", "total_debt", Some("6896000000")),
        // CurrentDebt (EQJGY) has no rows for this period.
        ("2026-09-30", "current_debt", None),
        ("2026-06-30", "current_debt", None),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const CASH_FLOW_ANNUAL: Case = Case {
    symbol: "PGR",
    statement: Statement::CashFlow,
    period: Period::Annual,
    currency: "USD",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("operating_cashflow", "17548000000"),
                ("capital_expenditures", "-348000000"),
                ("free_cash_flow", "17200000000"),
                ("net_income", "11308000000"),
                ("depreciation_and_amortization", "313000000"),
                ("cash_dividends_paid", "-2871000000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("operating_cashflow", "15119000000"),
                ("capital_expenditures", "-285000000"),
                ("free_cash_flow", "14834000000"),
                ("net_income", "8480000000"),
                ("depreciation_and_amortization", "284000000"),
                ("cash_dividends_paid", "-682000000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("operating_cashflow", "10643000000"),
                ("capital_expenditures", "-252000000"),
                ("free_cash_flow", "10391000000"),
                ("net_income", "3903000000"),
                ("depreciation_and_amortization", "285000000"),
                ("cash_dividends_paid", "-277000000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("operating_cashflow", "6849000000"),
                ("capital_expenditures", "-292000000"),
                ("free_cash_flow", "6557000000"),
                ("net_income", "722000000"),
                ("depreciation_and_amortization", "306000000"),
                ("cash_dividends_paid", "-261000000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2025-12-31",
            "change_in_working_capital",
            Some("6630000000"),
        ),
        (
            "2025-12-31",
            "repurchase_of_capital_stock",
            Some("-166000000"),
        ),
        ("2025-12-31", "stock_based_compensation", Some("132000000")),
        (
            "2024-12-31",
            "change_in_working_capital",
            Some("6514000000"),
        ),
        (
            "2024-12-31",
            "repurchase_of_capital_stock",
            Some("-634000000"),
        ),
        ("2024-12-31", "stock_based_compensation", Some("122000000")),
        (
            "2023-12-31",
            "change_in_working_capital",
            Some("6610000000"),
        ),
        (
            "2023-12-31",
            "repurchase_of_capital_stock",
            Some("-141000000"),
        ),
        ("2023-12-31", "stock_based_compensation", Some("121000000")),
        (
            "2022-12-31",
            "change_in_working_capital",
            Some("3587000000"),
        ),
        (
            "2022-12-31",
            "repurchase_of_capital_stock",
            Some("-99000000"),
        ),
        ("2022-12-31", "stock_based_compensation", Some("123000000")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const CASH_FLOW_QUARTERLY: Case = Case {
    symbol: "PGR",
    statement: Statement::CashFlow,
    period: Period::Quarterly,
    currency: "USD",
    cached: &[
        Row {
            period: "2026-09-30",
            values: &[
                ("operating_cashflow", "4518000000"),
                ("capital_expenditures", "-116000000"),
                ("free_cash_flow", "4402000000"),
                ("net_income", "2542000000"),
                ("depreciation_and_amortization", "97000000"),
                ("cash_dividends_paid", "-58000000"),
            ],
        },
        Row {
            period: "2026-06-30",
            values: &[
                ("operating_cashflow", "3607000000"),
                ("capital_expenditures", "-138000000"),
                ("free_cash_flow", "3469000000"),
                ("net_income", "3311000000"),
                ("depreciation_and_amortization", "82000000"),
                ("cash_dividends_paid", "-58000000"),
            ],
        },
        Row {
            period: "2026-03-31",
            values: &[
                ("operating_cashflow", "4367000000"),
                ("capital_expenditures", "-63000000"),
                ("free_cash_flow", "4304000000"),
                ("net_income", "2818000000"),
                ("depreciation_and_amortization", "75000000"),
                ("cash_dividends_paid", "-7972000000"),
            ],
        },
        Row {
            period: "2025-12-31",
            values: &[
                ("operating_cashflow", "3170000000"),
                ("capital_expenditures", "-121000000"),
                ("free_cash_flow", "3049000000"),
                ("net_income", "2951000000"),
                ("depreciation_and_amortization", "83000000"),
                ("cash_dividends_paid", "-59000000"),
            ],
        },
        Row {
            period: "2025-09-30",
            values: &[
                ("operating_cashflow", "5195000000"),
                ("capital_expenditures", "-66000000"),
                ("free_cash_flow", "5129000000"),
                ("net_income", "2615000000"),
                ("depreciation_and_amortization", "81000000"),
                ("cash_dividends_paid", "-58000000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2026-09-30",
            "change_in_working_capital",
            Some("1699000000"),
        ),
        (
            "2026-09-30",
            "repurchase_of_capital_stock",
            Some("-471000000"),
        ),
        ("2026-09-30", "stock_based_compensation", Some("43000000")),
        ("2026-06-30", "change_in_working_capital", Some("815000000")),
        (
            "2026-06-30",
            "repurchase_of_capital_stock",
            Some("-614000000"),
        ),
        ("2026-06-30", "stock_based_compensation", Some("36000000")),
        (
            "2026-03-31",
            "change_in_working_capital",
            Some("1382000000"),
        ),
        (
            "2026-03-31",
            "repurchase_of_capital_stock",
            Some("-478000000"),
        ),
        ("2026-03-31", "stock_based_compensation", Some("16000000")),
        ("2025-12-31", "change_in_working_capital", Some("380000000")),
        (
            "2025-12-31",
            "repurchase_of_capital_stock",
            Some("-59000000"),
        ),
        ("2025-12-31", "stock_based_compensation", Some("42000000")),
        (
            "2025-09-30",
            "change_in_working_capital",
            Some("2777000000"),
        ),
        ("2025-09-30", "stock_based_compensation", Some("42000000")),
        // CapitalExpenditureCalculated (EQUZ0) has no row for this quarter, and free cash flow
        // needs capex.
        ("2025-09-30", "capital_expenditures", None),
        ("2025-09-30", "free_cash_flow", None),
    ],
    added_rows: &[
        // Yahoo now returns this older period, with only a few values.
        Row {
            period: "2025-06-30",
            values: &[
                ("capital_expenditures", "-102000000"),
                ("repurchase_of_capital_stock", "-13000000"),
            ],
        },
    ],
    dropped_periods: &[],
};

pub(super) const CASH_FLOW_TRAILING: Case = Case {
    symbol: "PGR",
    statement: Statement::CashFlow,
    period: Period::Trailing,
    currency: "USD",
    cached: &[Row {
        period: "2026-09-30",
        values: &[
            ("operating_cashflow", "15662000000"),
            ("capital_expenditures", "-438000000"),
            ("free_cash_flow", "15224000000"),
            ("net_income", "11622000000"),
            ("depreciation_and_amortization", "337000000"),
            ("cash_dividends_paid", "-8147000000"),
        ],
    }],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2026-09-30",
            "change_in_working_capital",
            Some("4276000000"),
        ),
        (
            "2026-09-30",
            "repurchase_of_capital_stock",
            Some("-1622000000"),
        ),
        ("2026-09-30", "stock_based_compensation", Some("137000000")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};
