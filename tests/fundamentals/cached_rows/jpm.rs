//! JPM's statement rows as Tenable cached them on 2026-12-09, and how the rows the fork
//! builds from the recorded fixtures differ.
//! JPM was cached after Yahoo stopped sending the old revenue and diluted share types, and Tenable
//! cached no quarterly income statement or cash flow for it.

use super::{Case, Period, Row, Statement};

pub(super) const INCOME_ANNUAL: Case = Case {
    symbol: "JPM",
    statement: Statement::Income,
    period: Period::Annual,
    currency: "USD",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("interest_expense", "97898000000"),
                ("income_tax_expense", "15547000000"),
                ("depreciation_and_amortization", "8821000000"),
                ("net_income_from_continuing_operations", "57048000000"),
                ("net_income", "57048000000"),
                ("normalized_net_income", "56238585577.5191"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("interest_expense", "101350000000"),
                ("income_tax_expense", "16610000000"),
                ("depreciation_and_amortization", "7938000000"),
                ("net_income_from_continuing_operations", "58471000000"),
                ("net_income", "58471000000"),
                ("normalized_net_income", "53914403510.8749"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("interest_expense", "81321000000"),
                ("income_tax_expense", "12060000000"),
                ("depreciation_and_amortization", "7512000000"),
                ("net_income_from_continuing_operations", "49552000000"),
                ("net_income", "49552000000"),
                ("normalized_net_income", "51386728000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("interest_expense", "26097000000"),
                ("income_tax_expense", "8490000000"),
                ("depreciation_and_amortization", "7051000000"),
                ("net_income_from_continuing_operations", "37676000000"),
                ("net_income", "37676000000"),
                ("normalized_net_income", "37147232000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache: Yahoo had already stopped sending the old TotalRevenue and
        // DilutedAverageShares.
        ("2025-12-31", "diluted_average_shares", Some("2781500000")),
        ("2025-12-31", "total_revenue", Some("181847000000")),
        ("2024-12-31", "diluted_average_shares", Some("2879000000")),
        ("2024-12-31", "total_revenue", Some("169439000000")),
        ("2023-12-31", "diluted_average_shares", Some("2943100000")),
        ("2023-12-31", "total_revenue", Some("154952000000")),
        ("2022-12-31", "diluted_average_shares", Some("2970000000")),
        ("2022-12-31", "total_revenue", Some("127727000000")),
        // Banks have no InterestExpenseNetOfCapitalizedInterest (EQC28) rows. The old
        // InterestExpense isn't a fallback: its sign is the opposite.
        ("2025-12-31", "interest_expense", None),
        ("2024-12-31", "interest_expense", None),
        ("2023-12-31", "interest_expense", None),
        ("2022-12-31", "interest_expense", None),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2025-12-31", "normalized_net_income", Some("56238420000")),
        ("2024-12-31", "normalized_net_income", Some("53913071000")),
        // Not in the cache, which predates these fields. JPM has no stock-based compensation
        // (EQ2LG) rows.
        ("2025-12-31", "total_unusual_items", Some("-1030000000")),
        ("2024-12-31", "total_unusual_items", Some("-5851000000")),
        ("2023-12-31", "total_unusual_items", Some("2282000000")),
        ("2022-12-31", "total_unusual_items", Some("-648000000")),
        (
            "2025-12-31",
            "tax_effect_of_unusual_items",
            Some("-220420000"),
        ),
        (
            "2024-12-31",
            "tax_effect_of_unusual_items",
            Some("-1293071000"),
        ),
        (
            "2023-12-31",
            "tax_effect_of_unusual_items",
            Some("447272000"),
        ),
        (
            "2022-12-31",
            "tax_effect_of_unusual_items",
            Some("-119232000"),
        ),
        ("2025-12-31", "tax_rate", Some("0.214")),
        ("2024-12-31", "tax_rate", Some("0.221")),
        ("2023-12-31", "tax_rate", Some("0.196")),
        ("2022-12-31", "tax_rate", Some("0.184")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const INCOME_TRAILING: Case = Case {
    symbol: "JPM",
    statement: Statement::Income,
    period: Period::Trailing,
    currency: "USD",
    cached: &[Row {
        period: "2026-09-30",
        values: &[
            ("interest_expense", "98771000000"),
            ("income_tax_expense", "19310000000"),
            ("depreciation_and_amortization", "9896000000"),
            ("net_income_from_continuing_operations", "65979000000"),
            ("net_income", "65979000000"),
            ("normalized_net_income", "62258016168.5563"),
        ],
    }],
    changes: &[
        // Not in the cache: Yahoo had already stopped sending the old TotalRevenue and
        // DilutedAverageShares.
        ("2026-09-30", "diluted_average_shares", Some("2709425000")),
        ("2026-09-30", "total_revenue", Some("198653000000")),
        // Banks have no InterestExpenseNetOfCapitalizedInterest (EQC28) rows. The old
        // InterestExpense isn't a fallback: its sign is the opposite.
        ("2026-09-30", "interest_expense", None),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2026-09-30", "normalized_net_income", Some("62258017670")),
        // Not in the cache, which predates these fields. JPM has no stock-based compensation
        // (EQ2LG) rows.
        ("2026-09-30", "total_unusual_items", Some("-4810000000")),
        (
            "2026-09-30",
            "tax_effect_of_unusual_items",
            Some("-1089017670"),
        ),
        ("2026-09-30", "tax_rate", Some("0.226407")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const BALANCE_ANNUAL: Case = Case {
    symbol: "JPM",
    statement: Statement::Balance,
    period: Period::Annual,
    currency: "USD",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("total_assets", "4424900000000"),
                ("total_liabilities", "4062462000000"),
                ("total_equity", "362438000000"),
                ("cash", "343338000000"),
                ("long_term_debt", "433970000000"),
                ("shares_outstanding", "2696272576"),
                ("accounts_receivable", "111599000000"),
                ("accounts_payable", "186658000000"),
                ("net_property_plant_equipment", "36244000000"),
                ("goodwill", "52731000000"),
                ("intangible_assets", "11727000000"),
                ("total_debt", "499982000000"),
                ("current_debt", "66012000000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("total_assets", "4002814000000"),
                ("total_liabilities", "3658056000000"),
                ("total_equity", "344758000000"),
                ("cash", "469317000000"),
                ("long_term_debt", "401418000000"),
                ("shares_outstanding", "2797620401"),
                ("accounts_receivable", "101223000000"),
                ("accounts_payable", "153153000000"),
                ("net_property_plant_equipment", "32223000000"),
                ("goodwill", "52565000000"),
                ("intangible_assets", "11995000000"),
                ("total_debt", "454311000000"),
                ("current_debt", "52893000000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("total_assets", "3875393000000"),
                ("total_liabilities", "3547515000000"),
                ("total_equity", "327878000000"),
                ("cash", "624151000000"),
                ("long_term_debt", "391825000000"),
                ("shares_outstanding", "2876658594"),
                ("accounts_receivable", "107363000000"),
                ("accounts_payable", "161960000000"),
                ("net_property_plant_equipment", "30157000000"),
                ("goodwill", "52634000000"),
                ("intangible_assets", "11747000000"),
                ("total_debt", "436537000000"),
                ("current_debt", "44712000000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("total_assets", "3665743000000"),
                ("total_liabilities", "3373411000000"),
                ("total_equity", "292332000000"),
                ("cash", "567234000000"),
                ("long_term_debt", "295865000000"),
                ("shares_outstanding", "2934257801"),
                ("accounts_receivable", "125189000000"),
                ("accounts_payable", "188692000000"),
                ("net_property_plant_equipment", "27734000000"),
                ("goodwill", "51662000000"),
                ("intangible_assets", "9197000000"),
                ("total_debt", "339892000000"),
                ("current_debt", "44027000000"),
            ],
        },
    ],
    changes: &[
        // TradeAccountsPayableCurrent (EQNFD) has no rows for this period.
        ("2025-12-31", "accounts_payable", None),
        ("2024-12-31", "accounts_payable", None),
        ("2023-12-31", "accounts_payable", None),
        ("2022-12-31", "accounts_payable", None),
        // LongTermDebt (EQW4W) has no rows for this period.
        ("2025-12-31", "long_term_debt", None),
        ("2024-12-31", "long_term_debt", None),
        ("2023-12-31", "long_term_debt", None),
        ("2022-12-31", "long_term_debt", None),
        // CurrentDebt (EQJGY) has no rows for this period.
        ("2025-12-31", "current_debt", None),
        ("2024-12-31", "current_debt", None),
        ("2023-12-31", "current_debt", None),
        ("2022-12-31", "current_debt", None),
        // OtherIntangibleAssets (EQ01L) is a different figure, accepted as Morningstar's.
        ("2025-12-31", "intangible_assets", Some("2560000000")),
        ("2024-12-31", "intangible_assets", Some("2874000000")),
        ("2023-12-31", "intangible_assets", Some("3225000000")),
        ("2022-12-31", "intangible_assets", Some("1224000000")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const BALANCE_QUARTERLY: Case = Case {
    symbol: "JPM",
    statement: Statement::Balance,
    period: Period::Quarterly,
    currency: "USD",
    cached: &[
        Row {
            period: "2026-09-30",
            values: &[
                ("total_assets", "5091545000000"),
                ("total_liabilities", "4719177000000"),
                ("total_equity", "372368000000"),
                ("cash", "326271000000"),
                ("long_term_debt", "460160000000"),
                ("shares_outstanding", "2655609509"),
                ("accounts_receivable", "164997000000"),
                ("net_property_plant_equipment", "38678000000"),
                ("goodwill", "52717000000"),
                ("intangible_assets", "12153000000"),
                ("total_debt", "531499000000"),
                ("current_debt", "71339000000"),
            ],
        },
        Row {
            period: "2026-06-30",
            values: &[
                ("total_assets", "5015069000000"),
                ("total_liabilities", "4640471000000"),
                ("total_equity", "374598000000"),
                ("cash", "309811000000"),
                ("long_term_debt", "460523000000"),
                ("shares_outstanding", "2658186195"),
                ("accounts_receivable", "179939000000"),
                ("net_property_plant_equipment", "37701000000"),
                ("goodwill", "52711000000"),
                ("intangible_assets", "11593000000"),
                ("total_debt", "532953000000"),
                ("current_debt", "72430000000"),
            ],
        },
        Row {
            period: "2026-03-31",
            values: &[
                ("total_assets", "4900475000000"),
                ("total_liabilities", "4536437000000"),
                ("total_equity", "364038000000"),
                ("cash", "312142000000"),
                ("long_term_debt", "448764000000"),
                ("shares_outstanding", "2679511418"),
                ("accounts_receivable", "142334000000"),
                ("net_property_plant_equipment", "36771000000"),
                ("goodwill", "52706000000"),
                ("intangible_assets", "11583000000"),
                ("total_debt", "516812000000"),
                ("current_debt", "68048000000"),
            ],
        },
        Row {
            period: "2025-12-31",
            values: &[
                ("total_assets", "4424900000000"),
                ("total_liabilities", "4062462000000"),
                ("total_equity", "362438000000"),
                ("cash", "343338000000"),
                ("long_term_debt", "433970000000"),
                ("shares_outstanding", "2696272576"),
                ("accounts_receivable", "111599000000"),
                ("accounts_payable", "186658000000"),
                ("net_property_plant_equipment", "36244000000"),
                ("goodwill", "52731000000"),
                ("intangible_assets", "11727000000"),
                ("total_debt", "499982000000"),
                ("current_debt", "66012000000"),
            ],
        },
        Row {
            period: "2025-09-30",
            values: &[
                ("total_assets", "4560205000000"),
                ("total_liabilities", "4199993000000"),
                ("total_equity", "360212000000"),
                ("cash", "303436000000"),
                ("long_term_debt", "427203000000"),
                ("shares_outstanding", "2722262295"),
                ("accounts_receivable", "141876000000"),
                ("net_property_plant_equipment", "35063000000"),
                ("goodwill", "52717000000"),
                ("intangible_assets", "11725000000"),
                ("total_debt", "496558000000"),
                ("current_debt", "69355000000"),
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
        // TradeAccountsPayableCurrent (EQNFD) has no rows for this period.
        ("2025-12-31", "accounts_payable", None),
        // CurrentDebt (EQJGY) has no rows for this period.
        ("2026-09-30", "current_debt", None),
        ("2026-06-30", "current_debt", None),
        ("2026-03-31", "current_debt", None),
        ("2025-12-31", "current_debt", None),
        ("2025-09-30", "current_debt", None),
        // OtherIntangibleAssets (EQ01L) is a different figure, accepted as Morningstar's.
        ("2026-09-30", "intangible_assets", Some("2378000000")),
        ("2026-06-30", "intangible_assets", Some("2437000000")),
        ("2026-03-31", "intangible_assets", Some("2490000000")),
        ("2025-12-31", "intangible_assets", Some("2560000000")),
        ("2025-09-30", "intangible_assets", Some("2615000000")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const CASH_FLOW_ANNUAL: Case = Case {
    symbol: "JPM",
    statement: Statement::CashFlow,
    period: Period::Annual,
    currency: "USD",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("operating_cashflow", "-147782000000"),
                ("free_cash_flow", "-147782000000"),
                ("net_income", "57048000000"),
                ("depreciation_and_amortization", "8821000000"),
                ("change_in_working_capital", "-218801000000"),
                ("repurchase_of_capital_stock", "-34591000000"),
                ("cash_dividends_paid", "-16625000000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("operating_cashflow", "-42012000000"),
                ("free_cash_flow", "-42012000000"),
                ("net_income", "58471000000"),
                ("depreciation_and_amortization", "7938000000"),
                ("change_in_working_capital", "-114220000000"),
                ("repurchase_of_capital_stock", "-28680000000"),
                ("cash_dividends_paid", "-14783000000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("operating_cashflow", "12974000000"),
                ("free_cash_flow", "12974000000"),
                ("net_income", "49552000000"),
                ("depreciation_and_amortization", "7512000000"),
                ("change_in_working_capital", "-56168000000"),
                ("repurchase_of_capital_stock", "-9824000000"),
                ("cash_dividends_paid", "-13463000000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("operating_cashflow", "107119000000"),
                ("free_cash_flow", "107119000000"),
                ("net_income", "37676000000"),
                ("depreciation_and_amortization", "7051000000"),
                ("change_in_working_capital", "32686000000"),
                ("repurchase_of_capital_stock", "-10596000000"),
                ("cash_dividends_paid", "-13562000000"),
            ],
        },
    ],
    changes: &[
        // Banks have no CapitalExpenditureCalculated (EQUZ0) rows, and free cash flow needs capex.
        ("2025-12-31", "free_cash_flow", None),
        ("2024-12-31", "free_cash_flow", None),
        ("2023-12-31", "free_cash_flow", None),
        ("2022-12-31", "free_cash_flow", None),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const CASH_FLOW_TRAILING: Case = Case {
    symbol: "JPM",
    statement: Statement::CashFlow,
    period: Period::Trailing,
    currency: "USD",
    cached: &[Row {
        period: "2026-09-30",
        values: &[
            ("operating_cashflow", "-84159000000"),
            ("free_cash_flow", "-84159000000"),
            ("net_income", "65979000000"),
            ("depreciation_and_amortization", "9896000000"),
            ("change_in_working_capital", "-162617000000"),
            ("repurchase_of_capital_stock", "-26486000000"),
            ("cash_dividends_paid", "-17455000000"),
        ],
    }],
    changes: &[
        // Banks have no CapitalExpenditureCalculated (EQUZ0) rows, and free cash flow needs capex.
        ("2026-09-30", "free_cash_flow", None),
    ],
    added_rows: &[],
    dropped_periods: &[],
};
