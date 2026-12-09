//! GOOG's statement rows as Tenable cached them on 2026-12-06, and how the rows the fork
//! builds from the recorded fixtures differ.

use super::{Case, Period, Row, Statement};

pub(super) const INCOME_ANNUAL: Case = Case {
    symbol: "GOOG",
    statement: Statement::Income,
    period: Period::Annual,
    currency: "USD",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("total_revenue", "402836000000"),
                ("gross_profit", "240301000000"),
                ("operating_income", "129039000000"),
                ("interest_expense", "736000000"),
                ("income_tax_expense", "26656000000"),
                ("net_income_from_continuing_operations", "132170000000"),
                ("net_income", "132170000000"),
                ("normalized_net_income", "112003984000"),
                ("diluted_average_shares", "12230000000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("total_revenue", "350018000000"),
                ("gross_profit", "203712000000"),
                ("operating_income", "112390000000"),
                ("interest_expense", "268000000"),
                ("income_tax_expense", "19697000000"),
                ("net_income_from_continuing_operations", "100118000000"),
                ("net_income", "100118000000"),
                ("normalized_net_income", "98226968000"),
                ("diluted_average_shares", "12447000000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("total_revenue", "307394000000"),
                ("gross_profit", "174062000000"),
                ("operating_income", "84293000000"),
                ("interest_expense", "308000000"),
                ("income_tax_expense", "11922000000"),
                ("net_income_from_continuing_operations", "73795000000"),
                ("net_income", "73795000000"),
                ("normalized_net_income", "75569521000"),
                ("diluted_average_shares", "12722000000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("total_revenue", "282836000000"),
                ("gross_profit", "156633000000"),
                ("operating_income", "74842000000"),
                ("interest_expense", "357000000"),
                ("income_tax_expense", "11356000000"),
                ("depreciation_and_amortization", "13475000000"),
                ("net_income_from_continuing_operations", "59972000000"),
                ("net_income", "59972000000"),
                ("normalized_net_income", "65163493000"),
                ("diluted_average_shares", "13159000000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        ("2025-12-31", "cost_of_revenue", Some("-162535000000")),
        ("2024-12-31", "cost_of_revenue", Some("-146306000000")),
        ("2023-12-31", "cost_of_revenue", Some("-133332000000")),
        ("2022-12-31", "cost_of_revenue", Some("-126203000000")),
        // Not in the cache, which predates the fork mapping this field. Morningstar's EBIT
        // (EQQWX).
        ("2025-12-31", "ebit", Some("155225000000")),
        ("2024-12-31", "ebit", Some("115601000000")),
        ("2023-12-31", "ebit", Some("82160000000")),
        ("2022-12-31", "ebit", Some("69511000000")),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2025-12-31", "normalized_net_income", Some("132447056000")),
        ("2024-12-31", "normalized_net_income", Some("116933304000")),
        ("2023-12-31", "normalized_net_income", Some("93841663000")),
        ("2022-12-31", "normalized_net_income", Some("80896921000")),
        // Not in the cache, which predates these fields.
        ("2025-12-31", "total_unusual_items", Some("333000000")),
        ("2024-12-31", "total_unusual_items", Some("20114000000")),
        ("2023-12-31", "total_unusual_items", Some("23283000000")),
        ("2022-12-31", "total_unusual_items", Some("24881000000")),
        (
            "2025-12-31",
            "tax_effect_of_unusual_items",
            Some("55944000"),
        ),
        (
            "2024-12-31",
            "tax_effect_of_unusual_items",
            Some("3298696000"),
        ),
        (
            "2023-12-31",
            "tax_effect_of_unusual_items",
            Some("3236337000"),
        ),
        (
            "2022-12-31",
            "tax_effect_of_unusual_items",
            Some("3956079000"),
        ),
        (
            "2025-12-31",
            "stock_based_compensation",
            Some("24953000000"),
        ),
        (
            "2024-12-31",
            "stock_based_compensation",
            Some("22785000000"),
        ),
        (
            "2023-12-31",
            "stock_based_compensation",
            Some("22460000000"),
        ),
        (
            "2022-12-31",
            "stock_based_compensation",
            Some("19362000000"),
        ),
        ("2025-12-31", "tax_rate", Some("0.168")),
        ("2024-12-31", "tax_rate", Some("0.164")),
        ("2023-12-31", "tax_rate", Some("0.139")),
        ("2022-12-31", "tax_rate", Some("0.159")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const INCOME_QUARTERLY: Case = Case {
    symbol: "GOOG",
    statement: Statement::Income,
    period: Period::Quarterly,
    currency: "USD",
    cached: &[
        Row {
            period: "2026-09-30",
            values: &[
                ("total_revenue", "127577000000"),
                ("gross_profit", "76158000000"),
                ("operating_income", "40576000000"),
                ("interest_expense", "967000000"),
                ("income_tax_expense", "5887000000"),
                ("depreciation_and_amortization", "8369000000"),
                ("net_income_from_continuing_operations", "26468000000"),
                ("net_income", "26468000000"),
                ("normalized_net_income", "33850450000"),
                ("diluted_average_shares", "12368000000"),
            ],
        },
        Row {
            period: "2026-06-30",
            values: &[
                ("total_revenue", "119796000000"),
                ("gross_profit", "73853000000"),
                ("operating_income", "40770000000"),
                ("interest_expense", "1278000000"),
                ("income_tax_expense", "26560000000"),
                ("depreciation_and_amortization", "7104000000"),
                ("net_income_from_continuing_operations", "112193000000"),
                ("net_income", "112193000000"),
                ("normalized_net_income", "32232249000"),
                ("diluted_average_shares", "12309000000"),
            ],
        },
        Row {
            period: "2026-03-31",
            values: &[
                ("total_revenue", "109896000000"),
                ("gross_profit", "68625000000"),
                ("operating_income", "39696000000"),
                ("interest_expense", "533000000"),
                ("income_tax_expense", "14834000000"),
                ("depreciation_and_amortization", "6482000000"),
                ("net_income_from_continuing_operations", "62578000000"),
                ("net_income", "62578000000"),
                ("normalized_net_income", "32708508189.94"),
                ("diluted_average_shares", "12238000000"),
            ],
        },
        Row {
            period: "2025-12-31",
            values: &[
                ("total_revenue", "113829000000"),
                ("gross_profit", "68062000000"),
                ("operating_income", "35934000000"),
                ("interest_expense", "298000000"),
                ("income_tax_expense", "4662000000"),
                ("depreciation_and_amortization", "6040000000"),
                ("net_income_from_continuing_operations", "34455000000"),
                ("net_income", "34455000000"),
                ("normalized_net_income", "32438805123.09"),
                ("diluted_average_shares", "12228000000"),
            ],
        },
        Row {
            period: "2025-09-30",
            values: &[
                ("total_revenue", "102346000000"),
                ("gross_profit", "60977000000"),
                ("operating_income", "31228000000"),
                ("interest_expense", "143000000"),
                ("income_tax_expense", "9008000000"),
                ("depreciation_and_amortization", "5611000000"),
                ("net_income_from_continuing_operations", "34979000000"),
                ("net_income", "34979000000"),
                ("normalized_net_income", "26459891467.93"),
                ("diluted_average_shares", "12203000000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        ("2026-09-30", "cost_of_revenue", Some("-51419000000")),
        ("2026-06-30", "cost_of_revenue", Some("-45943000000")),
        ("2026-03-31", "cost_of_revenue", Some("-41271000000")),
        ("2025-12-31", "cost_of_revenue", Some("-45767000000")),
        ("2025-09-30", "cost_of_revenue", Some("-41369000000")),
        // Not in the cache, which predates the fork mapping this field. Morningstar's EBIT
        // (EQQWX).
        ("2026-09-30", "ebit", Some("31554000000")),
        ("2026-06-30", "ebit", Some("138601000000")),
        ("2026-03-31", "ebit", Some("76564000000")),
        ("2025-12-31", "ebit", Some("38206000000")),
        ("2025-09-30", "ebit", Some("43054000000")),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2026-09-30", "normalized_net_income", Some("48625166000")),
        ("2026-06-30", "normalized_net_income", Some("-41351155000")),
        ("2026-03-31", "normalized_net_income", Some("8843630528")),
        ("2025-12-31", "normalized_net_income", Some("19952315165")),
        ("2025-09-30", "normalized_net_income", Some("22918055000")),
        // DilutedWeightedAverageSharesOutstanding (EQAFC) is 0.016% above the old
        // DilutedAverageShares.
        ("2025-12-31", "diluted_average_shares", Some("12230000000")),
        // Not in the cache, which predates these fields.
        ("2026-09-30", "total_unusual_items", Some("27087000000")),
        ("2026-06-30", "total_unusual_items", Some("-189795000000")),
        ("2026-03-31", "total_unusual_items", Some("-66472000000")),
        ("2025-12-31", "total_unusual_items", Some("-16465000000")),
        ("2025-09-30", "total_unusual_items", Some("-15171000000")),
        (
            "2026-09-30",
            "tax_effect_of_unusual_items",
            Some("4929834000"),
        ),
        (
            "2026-06-30",
            "tax_effect_of_unusual_items",
            Some("-36250845000"),
        ),
        (
            "2026-03-31",
            "tax_effect_of_unusual_items",
            Some("-12737630528"),
        ),
        (
            "2025-12-31",
            "tax_effect_of_unusual_items",
            Some("-1962315165"),
        ),
        (
            "2025-09-30",
            "tax_effect_of_unusual_items",
            Some("-3110055000"),
        ),
        ("2026-09-30", "stock_based_compensation", Some("8630000000")),
        ("2026-06-30", "stock_based_compensation", Some("7957000000")),
        ("2026-03-31", "stock_based_compensation", Some("6751000000")),
        ("2025-12-31", "stock_based_compensation", Some("7071000000")),
        ("2025-09-30", "stock_based_compensation", Some("6368000000")),
        ("2026-09-30", "tax_rate", Some("0.182")),
        ("2026-06-30", "tax_rate", Some("0.191")),
        ("2026-03-31", "tax_rate", Some("0.191624")),
        ("2025-12-31", "tax_rate", Some("0.119181")),
        ("2025-09-30", "tax_rate", Some("0.205")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const INCOME_TRAILING: Case = Case {
    symbol: "GOOG",
    statement: Statement::Income,
    period: Period::Trailing,
    currency: "USD",
    cached: &[Row {
        period: "2026-09-30",
        values: &[
            ("total_revenue", "471098000000"),
            ("gross_profit", "286698000000"),
            ("operating_income", "156976000000"),
            ("interest_expense", "3076000000"),
            ("income_tax_expense", "51943000000"),
            ("depreciation_and_amortization", "27995000000"),
            ("net_income_from_continuing_operations", "235694000000"),
            ("net_income", "235694000000"),
            ("normalized_net_income", "129946887882.99"),
            ("diluted_average_shares", "12300500000"),
        ],
    }],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        ("2026-09-30", "cost_of_revenue", Some("-184400000000")),
        // Not in the cache, which predates the fork mapping this field. Morningstar's EBIT
        // (EQQWX).
        ("2026-09-30", "ebit", Some("284925000000")),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2026-09-30", "normalized_net_income", Some("154817739500")),
        // Not in the cache, which predates these fields.
        ("2026-09-30", "total_unusual_items", Some("-98700000000")),
        (
            "2026-09-30",
            "tax_effect_of_unusual_items",
            Some("-17823739500"),
        ),
        (
            "2026-09-30",
            "stock_based_compensation",
            Some("30409000000"),
        ),
        ("2026-09-30", "tax_rate", Some("0.180585")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const BALANCE_ANNUAL: Case = Case {
    symbol: "GOOG",
    statement: Statement::Balance,
    period: Period::Annual,
    currency: "USD",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("total_assets", "595281000000"),
                ("total_equity", "415265000000"),
                ("cash", "30708000000"),
                ("long_term_debt", "46547000000"),
                ("shares_outstanding", "12088000000"),
                ("current_assets", "206038000000"),
                ("current_liabilities", "102745000000"),
                ("accounts_receivable", "62886000000"),
                ("accounts_payable", "12200000000"),
                ("net_property_plant_equipment", "261818000000"),
                ("goodwill", "33380000000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("total_assets", "450256000000"),
                ("total_equity", "325084000000"),
                ("cash", "23466000000"),
                ("long_term_debt", "10883000000"),
                ("shares_outstanding", "12211000000"),
                ("current_assets", "163711000000"),
                ("current_liabilities", "89122000000"),
                ("accounts_receivable", "52340000000"),
                ("accounts_payable", "7987000000"),
                ("net_property_plant_equipment", "184624000000"),
                ("goodwill", "31885000000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("total_assets", "402392000000"),
                ("total_equity", "283379000000"),
                ("cash", "24048000000"),
                ("long_term_debt", "11870000000"),
                ("shares_outstanding", "12460000000"),
                ("current_assets", "171530000000"),
                ("current_liabilities", "81814000000"),
                ("accounts_receivable", "47964000000"),
                ("accounts_payable", "7493000000"),
                ("net_property_plant_equipment", "148436000000"),
                ("goodwill", "29198000000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("total_assets", "365264000000"),
                ("total_equity", "256144000000"),
                ("cash", "21879000000"),
                ("long_term_debt", "12857000000"),
                ("shares_outstanding", "12849000000"),
                ("current_assets", "164795000000"),
                ("current_liabilities", "69300000000"),
                ("accounts_receivable", "40258000000"),
                ("inventory", "2670000000"),
                ("accounts_payable", "5128000000"),
                ("net_property_plant_equipment", "127049000000"),
                ("goodwill", "28960000000"),
                ("intangible_assets", "2084000000"),
            ],
        },
        Row {
            period: "2021-12-31",
            values: &[
                ("inventory", "1170000000"),
                ("intangible_assets", "1417000000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2025-12-31",
            "cash_and_short_term_investments",
            Some("126843000000"),
        ),
        ("2025-12-31", "total_liabilities", Some("180016000000")),
        (
            "2024-12-31",
            "cash_and_short_term_investments",
            Some("95657000000"),
        ),
        ("2024-12-31", "total_liabilities", Some("125172000000")),
        (
            "2023-12-31",
            "cash_and_short_term_investments",
            Some("110916000000"),
        ),
        ("2023-12-31", "total_liabilities", Some("119013000000")),
        (
            "2022-12-31",
            "cash_and_short_term_investments",
            Some("113762000000"),
        ),
        ("2022-12-31", "total_liabilities", Some("109120000000")),
        // Not in the cache, which predates the fork mapping this field. Morningstar's TotalDebt
        // (EQRIO) equals the old TotalDebt the fork read on 2026-12-09.
        ("2025-12-31", "total_debt", Some("59291000000")),
        ("2024-12-31", "total_debt", Some("22574000000")),
        ("2023-12-31", "total_debt", Some("27121000000")),
        ("2022-12-31", "total_debt", Some("29679000000")),
        // OtherIntangibleAssets (EQ01L) is a different figure, accepted as Morningstar's.
        ("2022-12-31", "intangible_assets", Some("240000000")),
        ("2021-12-31", "intangible_assets", Some("138000000")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const BALANCE_QUARTERLY: Case = Case {
    symbol: "GOOG",
    statement: Statement::Balance,
    period: Period::Quarterly,
    currency: "USD",
    cached: &[
        Row {
            period: "2026-09-30",
            values: &[
                ("total_assets", "1003312000000"),
                ("total_liabilities", "325763000000"),
                ("total_equity", "677549000000"),
                ("cash", "56334000000"),
                ("long_term_debt", "125102000000"),
                ("shares_outstanding", "12294000000"),
                ("current_assets", "374665000000"),
                ("current_liabilities", "134501000000"),
                ("accounts_receivable", "72784000000"),
                ("inventory", "13308000000"),
                ("accounts_payable", "21975000000"),
                ("net_property_plant_equipment", "393100000000"),
                ("goodwill", "58117000000"),
                ("intangible_assets", "8817000000"),
            ],
        },
        Row {
            period: "2026-06-30",
            values: &[
                ("total_assets", "921983000000"),
                ("total_liabilities", "281503000000"),
                ("total_equity", "640480000000"),
                ("cash", "55911000000"),
                ("long_term_debt", "98165000000"),
                ("shares_outstanding", "12229934831"),
                ("current_assets", "343524000000"),
                ("current_liabilities", "126111000000"),
                ("accounts_receivable", "69175000000"),
                ("inventory", "9991000000"),
                ("accounts_payable", "20258000000"),
                ("net_property_plant_equipment", "338906000000"),
                ("goodwill", "57828000000"),
                ("intangible_assets", "9105000000"),
            ],
        },
        Row {
            period: "2026-03-31",
            values: &[
                ("total_assets", "703919000000"),
                ("total_liabilities", "225173000000"),
                ("total_equity", "478746000000"),
                ("cash", "38063000000"),
                ("long_term_debt", "77501000000"),
                ("shares_outstanding", "12116000000"),
                ("current_assets", "213753000000"),
                ("current_liabilities", "111188000000"),
                ("accounts_receivable", "62999000000"),
                ("accounts_payable", "16852000000"),
                ("net_property_plant_equipment", "296529000000"),
                ("goodwill", "57774000000"),
                ("intangible_assets", "9444000000"),
            ],
        },
        Row {
            period: "2025-12-31",
            values: &[
                ("total_assets", "595281000000"),
                ("total_liabilities", "180016000000"),
                ("total_equity", "415265000000"),
                ("cash", "30708000000"),
                ("long_term_debt", "46547000000"),
                ("shares_outstanding", "12088000000"),
                ("current_assets", "206038000000"),
                ("current_liabilities", "102745000000"),
                ("accounts_receivable", "62886000000"),
                ("accounts_payable", "12200000000"),
                ("net_property_plant_equipment", "261818000000"),
                ("goodwill", "33380000000"),
            ],
        },
        Row {
            period: "2025-09-30",
            values: &[
                ("total_assets", "536469000000"),
                ("total_liabilities", "149602000000"),
                ("total_equity", "386867000000"),
                ("cash", "23090000000"),
                ("long_term_debt", "21607000000"),
                ("shares_outstanding", "12077000000"),
                ("current_assets", "173947000000"),
                ("current_liabilities", "99550000000"),
                ("accounts_receivable", "57148000000"),
                ("accounts_payable", "10546000000"),
                ("net_property_plant_equipment", "238311000000"),
                ("goodwill", "33269000000"),
            ],
        },
        Row {
            period: "2025-03-31",
            values: &[("current_debt", "1000000000")],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2026-09-30",
            "cash_and_short_term_investments",
            Some("265098000000"),
        ),
        (
            "2026-06-30",
            "cash_and_short_term_investments",
            Some("242474000000"),
        ),
        (
            "2026-03-31",
            "cash_and_short_term_investments",
            Some("126840000000"),
        ),
        (
            "2025-12-31",
            "cash_and_short_term_investments",
            Some("126843000000"),
        ),
        (
            "2025-09-30",
            "cash_and_short_term_investments",
            Some("98496000000"),
        ),
        // Not in the cache, which predates the fork mapping this field. Morningstar's TotalDebt
        // (EQRIO) equals the old TotalDebt the fork read on 2026-12-09 for the two quarters the
        // old type covered, and also covers the three before them.
        ("2026-09-30", "total_debt", Some("141917000000")),
        ("2026-06-30", "total_debt", Some("112756000000")),
        ("2026-03-31", "total_debt", Some("90484000000")),
        ("2025-12-31", "total_debt", Some("59291000000")),
        ("2025-09-30", "total_debt", Some("33713000000")),
        // OtherIntangibleAssets (EQ01L) is a different figure, accepted as Morningstar's.
        ("2026-09-30", "intangible_assets", Some("267000000")),
        ("2026-06-30", "intangible_assets", Some("211000000")),
        ("2026-03-31", "intangible_assets", Some("195000000")),
    ],
    added_rows: &[],
    // The cached row had only the old CurrentDebt, and GOOG has no CurrentDebt (EQJGY) rows.
    dropped_periods: &["2025-03-31"],
};

pub(super) const CASH_FLOW_ANNUAL: Case = Case {
    symbol: "GOOG",
    statement: Statement::CashFlow,
    period: Period::Annual,
    currency: "USD",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("operating_cashflow", "164713000000"),
                ("capital_expenditures", "-91447000000"),
                ("free_cash_flow", "73266000000"),
                ("net_income", "132170000000"),
                ("cash_dividends_paid", "-10049000000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("operating_cashflow", "125299000000"),
                ("capital_expenditures", "-52535000000"),
                ("free_cash_flow", "72764000000"),
                ("net_income", "100118000000"),
                ("cash_dividends_paid", "-7363000000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("operating_cashflow", "101746000000"),
                ("capital_expenditures", "-32251000000"),
                ("free_cash_flow", "69495000000"),
                ("net_income", "73795000000"),
                ("cash_dividends_paid", "0"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("operating_cashflow", "91495000000"),
                ("capital_expenditures", "-31485000000"),
                ("free_cash_flow", "60010000000"),
                ("net_income", "59972000000"),
                ("depreciation_and_amortization", "13475000000"),
                ("cash_dividends_paid", "0"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        ("2025-12-31", "change_in_working_capital", Some("618000000")),
        (
            "2025-12-31",
            "depreciation_and_amortization",
            Some("21136000000"),
        ),
        (
            "2025-12-31",
            "repurchase_of_capital_stock",
            Some("-45709000000"),
        ),
        (
            "2025-12-31",
            "stock_based_compensation",
            Some("24953000000"),
        ),
        (
            "2024-12-31",
            "change_in_working_capital",
            Some("-8406000000"),
        ),
        (
            "2024-12-31",
            "depreciation_and_amortization",
            Some("15311000000"),
        ),
        (
            "2024-12-31",
            "repurchase_of_capital_stock",
            Some("-62222000000"),
        ),
        (
            "2024-12-31",
            "stock_based_compensation",
            Some("22785000000"),
        ),
        (
            "2023-12-31",
            "change_in_working_capital",
            Some("-3845000000"),
        ),
        (
            "2023-12-31",
            "depreciation_and_amortization",
            Some("11946000000"),
        ),
        (
            "2023-12-31",
            "repurchase_of_capital_stock",
            Some("-61504000000"),
        ),
        (
            "2023-12-31",
            "stock_based_compensation",
            Some("22460000000"),
        ),
        (
            "2022-12-31",
            "change_in_working_capital",
            Some("-2235000000"),
        ),
        (
            "2022-12-31",
            "repurchase_of_capital_stock",
            Some("-59296000000"),
        ),
        (
            "2022-12-31",
            "stock_based_compensation",
            Some("19362000000"),
        ),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const CASH_FLOW_QUARTERLY: Case = Case {
    symbol: "GOOG",
    statement: Statement::CashFlow,
    period: Period::Quarterly,
    currency: "USD",
    cached: &[
        Row {
            period: "2026-09-30",
            values: &[
                ("operating_cashflow", "42290000000"),
                ("capital_expenditures", "-51355000000"),
                ("free_cash_flow", "-9065000000"),
                ("net_income", "26468000000"),
                ("depreciation_and_amortization", "8369000000"),
                ("cash_dividends_paid", "-2936000000"),
            ],
        },
        Row {
            period: "2026-06-30",
            values: &[
                ("operating_cashflow", "39069000000"),
                ("capital_expenditures", "-44924000000"),
                ("free_cash_flow", "-5855000000"),
                ("net_income", "112193000000"),
                ("depreciation_and_amortization", "7104000000"),
                ("cash_dividends_paid", "-2689000000"),
            ],
        },
        Row {
            period: "2026-03-31",
            values: &[
                ("operating_cashflow", "45790000000"),
                ("capital_expenditures", "-35674000000"),
                ("free_cash_flow", "10116000000"),
                ("net_income", "62578000000"),
                ("depreciation_and_amortization", "6482000000"),
                ("cash_dividends_paid", "-2542000000"),
            ],
        },
        Row {
            period: "2025-12-31",
            values: &[
                ("operating_cashflow", "52402000000"),
                ("capital_expenditures", "-27851000000"),
                ("free_cash_flow", "24551000000"),
                ("net_income", "34455000000"),
                ("depreciation_and_amortization", "6040000000"),
                ("cash_dividends_paid", "-2536000000"),
            ],
        },
        Row {
            period: "2025-09-30",
            values: &[
                ("operating_cashflow", "48414000000"),
                ("capital_expenditures", "-23953000000"),
                ("free_cash_flow", "24461000000"),
                ("net_income", "34979000000"),
                ("depreciation_and_amortization", "5611000000"),
                ("cash_dividends_paid", "-2536000000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2026-09-30",
            "change_in_working_capital",
            Some("-17428000000"),
        ),
        ("2026-09-30", "repurchase_of_capital_stock", Some("0")),
        ("2026-09-30", "stock_based_compensation", Some("8630000000")),
        (
            "2026-06-30",
            "change_in_working_capital",
            Some("-11700000000"),
        ),
        ("2026-06-30", "repurchase_of_capital_stock", Some("0")),
        ("2026-06-30", "stock_based_compensation", Some("7957000000")),
        (
            "2026-03-31",
            "change_in_working_capital",
            Some("-1402000000"),
        ),
        ("2026-03-31", "repurchase_of_capital_stock", Some("0")),
        ("2026-03-31", "stock_based_compensation", Some("6751000000")),
        (
            "2025-12-31",
            "change_in_working_capital",
            Some("4707000000"),
        ),
        (
            "2025-12-31",
            "repurchase_of_capital_stock",
            Some("-5899000000"),
        ),
        ("2025-12-31", "stock_based_compensation", Some("7071000000")),
        (
            "2025-09-30",
            "change_in_working_capital",
            Some("3783000000"),
        ),
        (
            "2025-09-30",
            "repurchase_of_capital_stock",
            Some("-11504000000"),
        ),
        ("2025-09-30", "stock_based_compensation", Some("6368000000")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const CASH_FLOW_TRAILING: Case = Case {
    symbol: "GOOG",
    statement: Statement::CashFlow,
    period: Period::Trailing,
    currency: "USD",
    cached: &[Row {
        period: "2026-09-30",
        values: &[
            ("operating_cashflow", "179551000000"),
            ("capital_expenditures", "-159804000000"),
            ("free_cash_flow", "19747000000"),
            ("net_income", "235694000000"),
            ("depreciation_and_amortization", "27995000000"),
            ("cash_dividends_paid", "-10703000000"),
        ],
    }],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2026-09-30",
            "change_in_working_capital",
            Some("-25823000000"),
        ),
        (
            "2026-09-30",
            "repurchase_of_capital_stock",
            Some("-5899000000"),
        ),
        (
            "2026-09-30",
            "stock_based_compensation",
            Some("30409000000"),
        ),
    ],
    added_rows: &[],
    dropped_periods: &[],
};
