//! NVO's statement rows as Tenable cached them on 2026-12-06, and how the rows the fork
//! builds from the recorded fixtures differ.

use super::{Case, Period, Row, Statement};

pub(super) const INCOME_ANNUAL: Case = Case {
    symbol: "NVO",
    statement: Statement::Income,
    period: Period::Annual,
    currency: "DKK",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("total_revenue", "309064000000"),
                ("gross_profit", "250276000000"),
                ("operating_income", "127658000000"),
                ("interest_expense", "4207000000"),
                ("income_tax_expense", "28106000000"),
                ("depreciation_and_amortization", "14666000000"),
                ("net_income_from_continuing_operations", "102434000000"),
                ("net_income", "102434000000"),
                ("normalized_net_income", "97664627761.61"),
                ("diluted_average_shares", "4447700000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("total_revenue", "290403000000"),
                ("gross_profit", "245881000000"),
                ("operating_income", "128339000000"),
                ("interest_expense", "1640000000"),
                ("income_tax_expense", "26203000000"),
                ("depreciation_and_amortization", "8545000000"),
                ("net_income_from_continuing_operations", "100988000000"),
                ("net_income", "100988000000"),
                ("normalized_net_income", "101813746475.77"),
                ("diluted_average_shares", "4463000000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("total_revenue", "232261000000"),
                ("gross_profit", "196496000000"),
                ("operating_income", "102574000000"),
                ("interest_expense", "542000000"),
                ("income_tax_expense", "20991000000"),
                ("depreciation_and_amortization", "9413000000"),
                ("net_income_from_continuing_operations", "83683000000"),
                ("net_income", "83683000000"),
                ("normalized_net_income", "82333489000"),
                ("diluted_average_shares", "4494800000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("total_revenue", "176954000000"),
                ("gross_profit", "148506000000"),
                ("operating_income", "74809000000"),
                ("interest_expense", "378000000"),
                ("income_tax_expense", "13537000000"),
                ("depreciation_and_amortization", "7362000000"),
                ("net_income_from_continuing_operations", "55525000000"),
                ("net_income", "55525000000"),
                ("normalized_net_income", "59736352000"),
                ("diluted_average_shares", "4544600000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        ("2025-12-31", "cost_of_revenue", Some("-58788000000")),
        ("2024-12-31", "cost_of_revenue", Some("-44522000000")),
        ("2023-12-31", "cost_of_revenue", Some("-35765000000")),
        ("2022-12-31", "cost_of_revenue", Some("-28448000000")),
        // Not in the cache, which predates the fork mapping this field. Morningstar's EBIT
        // (EQQWX).
        ("2025-12-31", "ebit", Some("133478000000")),
        ("2024-12-31", "ebit", Some("126993000000")),
        ("2023-12-31", "ebit", Some("104147000000")),
        ("2022-12-31", "ebit", Some("69201000000")),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2025-12-31", "normalized_net_income", Some("116407000000")),
        ("2024-12-31", "normalized_net_income", Some("110557000000")),
        ("2023-12-31", "normalized_net_income", Some("83653437000")),
        ("2022-12-31", "normalized_net_income", Some("56599144000")),
        // Not in the cache, which predates these fields. Stock-based compensation (EQ2LG) has
        // no row for 2025.
        ("2025-12-31", "total_unusual_items", Some("7245000000")),
        ("2024-12-31", "total_unusual_items", Some("10579000000")),
        ("2023-12-31", "total_unusual_items", Some("-37000000")),
        ("2022-12-31", "total_unusual_items", Some("1336000000")),
        (
            "2025-12-31",
            "tax_effect_of_unusual_items",
            Some("1557675000"),
        ),
        (
            "2024-12-31",
            "tax_effect_of_unusual_items",
            Some("2179274000"),
        ),
        (
            "2023-12-31",
            "tax_effect_of_unusual_items",
            Some("-7437000"),
        ),
        (
            "2022-12-31",
            "tax_effect_of_unusual_items",
            Some("261856000"),
        ),
        ("2024-12-31", "stock_based_compensation", Some("2289000000")),
        ("2023-12-31", "stock_based_compensation", Some("2149000000")),
        ("2022-12-31", "stock_based_compensation", Some("1539000000")),
        ("2025-12-31", "tax_rate", Some("0.215")),
        ("2024-12-31", "tax_rate", Some("0.206")),
        ("2023-12-31", "tax_rate", Some("0.201")),
        ("2022-12-31", "tax_rate", Some("0.196")),
    ],
    added_rows: &[
        // Stock-based compensation (EQ2LG) reaches back one more year.
        Row {
            period: "2021-12-31",
            values: &[("stock_based_compensation", "1040000000")],
        },
    ],
    dropped_periods: &[],
};

pub(super) const INCOME_QUARTERLY: Case = Case {
    symbol: "NVO",
    statement: Statement::Income,
    period: Period::Quarterly,
    currency: "DKK",
    cached: &[
        Row {
            period: "2026-09-30",
            values: &[
                ("total_revenue", "79195000000"),
                ("gross_profit", "60958000000"),
                ("operating_income", "23011000000"),
                ("interest_expense", "1577000000"),
                ("income_tax_expense", "4694000000"),
                ("depreciation_and_amortization", "14372000000"),
                ("net_income_from_continuing_operations", "16740000000"),
                ("net_income", "16740000000"),
                ("normalized_net_income", "16740000000"),
                ("diluted_average_shares", "4416886544"),
            ],
        },
        Row {
            period: "2026-06-30",
            values: &[
                ("total_revenue", "78488000000"),
                ("gross_profit", "61388000000"),
                ("operating_income", "27061000000"),
                ("interest_expense", "1500000000"),
                ("income_tax_expense", "5886000000"),
                ("depreciation_and_amortization", "10304000000"),
                ("net_income_from_continuing_operations", "20989000000"),
                ("net_income", "20989000000"),
                ("normalized_net_income", "20989000000"),
                ("diluted_average_shares", "4435800000"),
            ],
        },
        Row {
            period: "2026-03-31",
            values: &[
                ("total_revenue", "96823000000"),
                ("gross_profit", "83225000000"),
                ("operating_income", "59618000000"),
                ("interest_expense", "3499000000"),
                ("income_tax_expense", "13615000000"),
                ("depreciation_and_amortization", "3536000000"),
                ("net_income_from_continuing_operations", "48557000000"),
                ("net_income", "48557000000"),
                ("normalized_net_income", "48557000000"),
                ("diluted_average_shares", "4448700000"),
            ],
        },
        Row {
            period: "2025-12-31",
            values: &[
                ("total_revenue", "79144000000"),
                ("gross_profit", "63996000000"),
                ("operating_income", "31736000000"),
                ("interest_expense", "-4406000000"),
                ("income_tax_expense", "7294000000"),
                ("depreciation_and_amortization", "-1754000000"),
                ("net_income_from_continuing_operations", "26891000000"),
                ("net_income", "26891000000"),
                ("normalized_net_income", "26891000000"),
                ("diluted_average_shares", "4449400000"),
            ],
        },
        Row {
            period: "2025-09-30",
            values: &[
                ("total_revenue", "74976000000"),
                ("gross_profit", "57072000000"),
                ("operating_income", "23682000000"),
                ("income_tax_expense", "5511000000"),
                ("depreciation_and_amortization", "7757000000"),
                ("net_income_from_continuing_operations", "20006000000"),
                ("net_income", "20006000000"),
                ("normalized_net_income", "20006000000"),
                ("diluted_average_shares", "4445777778"),
            ],
        },
        Row {
            period: "2025-06-30",
            values: &[("interest_expense", "4958000000")],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        ("2026-09-30", "cost_of_revenue", Some("-18237000000")),
        ("2026-06-30", "cost_of_revenue", Some("-17100000000")),
        ("2026-03-31", "cost_of_revenue", Some("-13598000000")),
        ("2025-12-31", "cost_of_revenue", Some("-15148000000")),
        ("2025-09-30", "cost_of_revenue", Some("-17904000000")),
        // Not in the cache, which predates the fork mapping this field. Morningstar's EBIT
        // (EQQWX).
        ("2026-09-30", "ebit", Some("23011000000")),
        ("2026-06-30", "ebit", Some("27061000000")),
        ("2026-03-31", "ebit", Some("59618000000")),
        ("2025-12-31", "ebit", Some("31736000000")),
        ("2025-09-30", "ebit", Some("23682000000")),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2026-06-30", "normalized_net_income", Some("27421000000")),
        ("2026-03-31", "normalized_net_income", Some("29479000000")),
        ("2025-12-31", "normalized_net_income", Some("28659000000")),
        ("2025-09-30", "normalized_net_income", Some("29179000000")),
        // InterestExpenseNetOfCapitalizedInterest (EQC28) has no row for this period.
        ("2025-12-31", "interest_expense", None),
        // Not in the cache, which predates these fields. NVO reports no unusual items for these
        // quarters, and stock-based compensation (EQ2LG) has no quarterly rows.
        ("2026-09-30", "total_unusual_items", Some("0")),
        ("2026-06-30", "total_unusual_items", Some("0")),
        ("2026-03-31", "total_unusual_items", Some("0")),
        ("2025-12-31", "total_unusual_items", Some("0")),
        ("2025-09-30", "total_unusual_items", Some("0")),
        ("2026-09-30", "tax_effect_of_unusual_items", Some("0")),
        ("2026-06-30", "tax_effect_of_unusual_items", Some("0")),
        ("2026-03-31", "tax_effect_of_unusual_items", Some("0")),
        ("2025-12-31", "tax_effect_of_unusual_items", Some("0")),
        ("2025-09-30", "tax_effect_of_unusual_items", Some("0")),
        ("2026-09-30", "tax_rate", Some("0.219")),
        ("2026-06-30", "tax_rate", Some("0.219")),
        ("2026-03-31", "tax_rate", Some("0.219")),
        ("2025-12-31", "tax_rate", Some("0.213")),
        ("2025-09-30", "tax_rate", Some("0.216")),
    ],
    added_rows: &[
        // Yahoo now returns this older period, with only a few values.
        Row {
            period: "2025-03-31",
            values: &[("interest_expense", "-5183000000")],
        },
    ],
    dropped_periods: &[],
};

pub(super) const INCOME_TRAILING: Case = Case {
    symbol: "NVO",
    statement: Statement::Income,
    period: Period::Trailing,
    currency: "DKK",
    cached: &[Row {
        period: "2026-09-30",
        values: &[
            ("total_revenue", "333650000000"),
            ("gross_profit", "269567000000"),
            ("operating_income", "141426000000"),
            ("interest_expense", "1727000000"),
            ("income_tax_expense", "31489000000"),
            ("depreciation_and_amortization", "26458000000"),
            ("net_income_from_continuing_operations", "113177000000"),
            ("net_income", "113177000000"),
            ("normalized_net_income", "108421979428.48"),
            ("diluted_average_shares", "4440182626"),
        ],
    }],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        ("2026-09-30", "cost_of_revenue", Some("-64083000000")),
        // Not in the cache, which predates the fork mapping this field. Morningstar's EBIT
        // (EQQWX).
        ("2026-09-30", "ebit", Some("141426000000")),
        // InterestExpenseNetOfCapitalizedInterest (EQC28) has no row for this period.
        ("2026-09-30", "interest_expense", None),
        // Morningstar's normalized income (EQHQA) replaces Yahoo's old definition.
        ("2026-09-30", "normalized_net_income", Some("113177000000")),
        // Not in the cache, which predates these fields. Stock-based compensation (EQ2LG) has
        // no row for this period.
        ("2026-09-30", "total_unusual_items", Some("0")),
        ("2026-09-30", "tax_effect_of_unusual_items", Some("0")),
        ("2026-09-30", "tax_rate", Some("0.2175")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const BALANCE_ANNUAL: Case = Case {
    symbol: "NVO",
    statement: Statement::Balance,
    period: Period::Annual,
    currency: "DKK",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("total_assets", "542902000000"),
                ("total_liabilities", "348855000000"),
                ("total_equity", "194047000000"),
                ("cash", "26464000000"),
                ("long_term_debt", "111705000000"),
                ("shares_outstanding", "4443479341"),
                ("current_assets", "172453000000"),
                ("current_liabilities", "215661000000"),
                ("accounts_receivable", "70856000000"),
                ("inventory", "49623000000"),
                ("accounts_payable", "153107000000"),
                ("net_property_plant_equipment", "208378000000"),
                ("goodwill", "19845000000"),
                ("intangible_assets", "110208000000"),
                ("current_debt", "10681000000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("total_assets", "465630000000"),
                ("total_liabilities", "322144000000"),
                ("total_equity", "143486000000"),
                ("cash", "15655000000"),
                ("long_term_debt", "84246000000"),
                ("shares_outstanding", "4441340468"),
                ("current_assets", "161788000000"),
                ("current_liabilities", "217614000000"),
                ("accounts_receivable", "71949000000"),
                ("inventory", "40849000000"),
                ("accounts_payable", "151593000000"),
                ("net_property_plant_equipment", "161680000000"),
                ("goodwill", "20017000000"),
                ("intangible_assets", "90804000000"),
                ("current_debt", "11775000000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("total_assets", "314486000000"),
                ("total_liabilities", "207925000000"),
                ("total_equity", "106561000000"),
                ("cash", "14392000000"),
                ("long_term_debt", "15976000000"),
                ("shares_outstanding", "4458287946"),
                ("current_assets", "139646000000"),
                ("current_liabilities", "169655000000"),
                ("accounts_receivable", "64770000000"),
                ("inventory", "31811000000"),
                ("accounts_payable", "25606000000"),
                ("net_property_plant_equipment", "90961000000"),
                ("goodwill", "4464000000"),
                ("intangible_assets", "55942000000"),
                ("current_debt", "5304000000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("total_assets", "241257000000"),
                ("total_liabilities", "157771000000"),
                ("total_equity", "83486000000"),
                ("cash", "12653000000"),
                ("long_term_debt", "20775000000"),
                ("shares_outstanding", "4499800000"),
                ("current_assets", "108194000000"),
                ("current_liabilities", "120940000000"),
                ("accounts_receivable", "50560000000"),
                ("inventory", "24388000000"),
                ("accounts_payable", "15587000000"),
                ("net_property_plant_equipment", "66671000000"),
                ("goodwill", "4615000000"),
                ("intangible_assets", "46324000000"),
                ("current_debt", "480000000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2025-12-31",
            "cash_and_short_term_investments",
            Some("26962000000"),
        ),
        (
            "2024-12-31",
            "cash_and_short_term_investments",
            Some("26308000000"),
        ),
        (
            "2023-12-31",
            "cash_and_short_term_investments",
            Some("30230000000"),
        ),
        (
            "2022-12-31",
            "cash_and_short_term_investments",
            Some("23574000000"),
        ),
        // Not in the cache, which predates the fork mapping this field. Morningstar's TotalDebt
        // (EQRIO) equals the old TotalDebt the fork read on 2026-12-09.
        ("2025-12-31", "total_debt", Some("130958000000")),
        ("2024-12-31", "total_debt", Some("102787000000")),
        ("2023-12-31", "total_debt", Some("27006000000")),
        ("2022-12-31", "total_debt", Some("25784000000")),
        // CurrentDebt (EQJGY) is a different figure, accepted as Morningstar's.
        ("2025-12-31", "current_debt", Some("928000000")),
        ("2024-12-31", "current_debt", Some("5792000000")),
        ("2023-12-31", "current_debt", Some("456000000")),
        // OtherIntangibleAssets (EQ01L) has no rows for NVO.
        ("2025-12-31", "intangible_assets", None),
        ("2024-12-31", "intangible_assets", None),
        ("2023-12-31", "intangible_assets", None),
        ("2022-12-31", "intangible_assets", None),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const BALANCE_QUARTERLY: Case = Case {
    symbol: "NVO",
    statement: Statement::Balance,
    period: Period::Quarterly,
    currency: "DKK",
    cached: &[
        Row {
            period: "2026-09-30",
            values: &[
                ("total_assets", "599160000000"),
                ("total_liabilities", "381358000000"),
                ("total_equity", "217802000000"),
                ("cash", "44151000000"),
                ("long_term_debt", "117742000000"),
                ("shares_outstanding", "4414845124"),
                ("current_assets", "210768000000"),
                ("current_liabilities", "249450000000"),
                ("accounts_receivable", "95118000000"),
                ("inventory", "51205000000"),
                ("accounts_payable", "155488000000"),
                ("net_property_plant_equipment", "240787000000"),
                ("goodwill", "19422000000"),
                ("intangible_assets", "92351000000"),
                ("current_debt", "16738000000"),
            ],
        },
        Row {
            period: "2026-06-30",
            values: &[
                ("total_assets", "594941000000"),
                ("total_liabilities", "373664000000"),
                ("total_equity", "221277000000"),
                ("cash", "44482000000"),
                ("long_term_debt", "121794000000"),
                ("shares_outstanding", "4424805520"),
                ("current_assets", "208696000000"),
                ("current_liabilities", "239083000000"),
                ("accounts_receivable", "88949000000"),
                ("inventory", "51352000000"),
                ("accounts_payable", "154792000000"),
                ("net_property_plant_equipment", "231758000000"),
                ("goodwill", "19890000000"),
                ("intangible_assets", "102167000000"),
                ("current_debt", "18333000000"),
            ],
        },
        Row {
            period: "2026-03-31",
            values: &[
                ("total_assets", "559221000000"),
                ("total_liabilities", "356156000000"),
                ("total_equity", "203065000000"),
                ("cash", "21127000000"),
                ("long_term_debt", "119172000000"),
                ("shares_outstanding", "4437642209"),
                ("current_assets", "177317000000"),
                ("current_liabilities", "225158000000"),
                ("accounts_receivable", "82565000000"),
                ("inventory", "51352000000"),
                ("accounts_payable", "134053000000"),
                ("net_property_plant_equipment", "219974000000"),
                ("goodwill", "19877000000"),
                ("intangible_assets", "110033000000"),
                ("current_debt", "27210000000"),
            ],
        },
        Row {
            period: "2025-12-31",
            values: &[
                ("total_assets", "542902000000"),
                ("total_liabilities", "348855000000"),
                ("total_equity", "194047000000"),
                ("cash", "26464000000"),
                ("long_term_debt", "111705000000"),
                ("shares_outstanding", "4443479341"),
                ("current_assets", "172453000000"),
                ("current_liabilities", "215661000000"),
                ("accounts_receivable", "70856000000"),
                ("inventory", "49623000000"),
                ("accounts_payable", "153107000000"),
                ("net_property_plant_equipment", "208378000000"),
                ("goodwill", "19845000000"),
                ("intangible_assets", "110208000000"),
                ("current_debt", "10681000000"),
            ],
        },
        Row {
            period: "2025-09-30",
            values: &[
                ("total_assets", "512288000000"),
                ("total_liabilities", "342392000000"),
                ("total_equity", "169896000000"),
                ("cash", "32084000000"),
                ("long_term_debt", "89180000000"),
                ("shares_outstanding", "4441340468"),
                ("current_assets", "181883000000"),
                ("current_liabilities", "234358000000"),
                ("accounts_receivable", "75421000000"),
                ("inventory", "47504000000"),
                ("accounts_payable", "23904000000"),
                ("net_property_plant_equipment", "193244000000"),
                ("intangible_assets", "106587000000"),
                ("current_debt", "12034000000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2026-09-30",
            "cash_and_short_term_investments",
            Some("46352000000"),
        ),
        (
            "2026-06-30",
            "cash_and_short_term_investments",
            Some("44982000000"),
        ),
        (
            "2026-03-31",
            "cash_and_short_term_investments",
            Some("21626000000"),
        ),
        (
            "2025-12-31",
            "cash_and_short_term_investments",
            Some("26962000000"),
        ),
        (
            "2025-09-30",
            "cash_and_short_term_investments",
            Some("32583000000"),
        ),
        // LongTermDebt (EQW4W) has no rows for this period.
        ("2026-09-30", "long_term_debt", None),
        ("2026-06-30", "long_term_debt", None),
        ("2026-03-31", "long_term_debt", None),
        ("2025-09-30", "long_term_debt", None),
        // Not in the cache, which predates the fork mapping this field. Morningstar's TotalDebt
        // (EQRIO) equals the old TotalDebt the fork read on 2026-12-09.
        ("2026-09-30", "total_debt", Some("134480000000")),
        ("2026-06-30", "total_debt", Some("140127000000")),
        ("2026-03-31", "total_debt", Some("146382000000")),
        ("2025-12-31", "total_debt", Some("130958000000")),
        ("2025-09-30", "total_debt", Some("101214000000")),
        // CurrentDebt (EQJGY) is a different figure, accepted as Morningstar's, and has a row
        // only for the year-end quarter.
        ("2026-09-30", "current_debt", None),
        ("2026-06-30", "current_debt", None),
        ("2026-03-31", "current_debt", None),
        ("2025-12-31", "current_debt", Some("928000000")),
        ("2025-09-30", "current_debt", None),
        // OtherIntangibleAssets (EQ01L) has no rows for NVO.
        ("2026-09-30", "intangible_assets", None),
        ("2026-06-30", "intangible_assets", None),
        ("2026-03-31", "intangible_assets", None),
        ("2025-12-31", "intangible_assets", None),
        ("2025-09-30", "intangible_assets", None),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const CASH_FLOW_ANNUAL: Case = Case {
    symbol: "NVO",
    statement: Statement::CashFlow,
    period: Period::Annual,
    currency: "DKK",
    cached: &[
        Row {
            period: "2025-12-31",
            values: &[
                ("operating_cashflow", "119102000000"),
                ("capital_expenditures", "-90113000000"),
                ("free_cash_flow", "28989000000"),
                ("net_income", "102434000000"),
                ("depreciation_and_amortization", "14666000000"),
                ("cash_dividends_paid", "-51763000000"),
            ],
        },
        Row {
            period: "2024-12-31",
            values: &[
                ("operating_cashflow", "120968000000"),
                ("capital_expenditures", "-51309000000"),
                ("free_cash_flow", "69659000000"),
                ("net_income", "100988000000"),
                ("depreciation_and_amortization", "8545000000"),
                ("cash_dividends_paid", "-44140000000"),
            ],
        },
        Row {
            period: "2023-12-31",
            values: &[
                ("operating_cashflow", "108908000000"),
                ("capital_expenditures", "-38896000000"),
                ("free_cash_flow", "70012000000"),
                ("net_income", "83683000000"),
                ("depreciation_and_amortization", "9413000000"),
                ("cash_dividends_paid", "-31767000000"),
            ],
        },
        Row {
            period: "2022-12-31",
            values: &[
                ("operating_cashflow", "78887000000"),
                ("capital_expenditures", "-14753000000"),
                ("free_cash_flow", "64134000000"),
                ("net_income", "55525000000"),
                ("depreciation_and_amortization", "7362000000"),
                ("cash_dividends_paid", "-25303000000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2025-12-31",
            "change_in_working_capital",
            Some("3737000000"),
        ),
        (
            "2025-12-31",
            "repurchase_of_capital_stock",
            Some("-1388000000"),
        ),
        (
            "2024-12-31",
            "change_in_working_capital",
            Some("2589000000"),
        ),
        (
            "2024-12-31",
            "repurchase_of_capital_stock",
            Some("-20181000000"),
        ),
        ("2024-12-31", "stock_based_compensation", Some("2289000000")),
        (
            "2023-12-31",
            "change_in_working_capital",
            Some("19713000000"),
        ),
        (
            "2023-12-31",
            "repurchase_of_capital_stock",
            Some("-29924000000"),
        ),
        ("2023-12-31", "stock_based_compensation", Some("2149000000")),
        (
            "2022-12-31",
            "change_in_working_capital",
            Some("-5535000000"),
        ),
        (
            "2022-12-31",
            "repurchase_of_capital_stock",
            Some("-24086000000"),
        ),
        ("2022-12-31", "stock_based_compensation", Some("1539000000")),
    ],
    added_rows: &[
        // Yahoo now returns this older period, with only a few values.
        Row {
            period: "2021-12-31",
            values: &[("stock_based_compensation", "1040000000")],
        },
    ],
    dropped_periods: &[],
};

pub(super) const CASH_FLOW_QUARTERLY: Case = Case {
    symbol: "NVO",
    statement: Statement::CashFlow,
    period: Period::Quarterly,
    currency: "DKK",
    cached: &[
        Row {
            period: "2026-09-30",
            values: &[
                ("operating_cashflow", "41710000000"),
                ("capital_expenditures", "-13679000000"),
                ("free_cash_flow", "28031000000"),
                ("net_income", "16740000000"),
                ("depreciation_and_amortization", "14372000000"),
                ("cash_dividends_paid", "-16584000000"),
            ],
        },
        Row {
            period: "2026-06-30",
            values: &[
                ("operating_cashflow", "55199000000"),
                ("capital_expenditures", "-12801000000"),
                ("free_cash_flow", "42398000000"),
                ("net_income", "20989000000"),
                ("depreciation_and_amortization", "10304000000"),
                ("cash_dividends_paid", "0"),
            ],
        },
        Row {
            period: "2026-03-31",
            values: &[
                ("operating_cashflow", "24084000000"),
                ("capital_expenditures", "-12039000000"),
                ("free_cash_flow", "12045000000"),
                ("net_income", "48557000000"),
                ("depreciation_and_amortization", "3536000000"),
                ("cash_dividends_paid", "-35312000000"),
            ],
        },
        Row {
            period: "2025-12-31",
            values: &[
                ("operating_cashflow", "6332000000"),
                ("capital_expenditures", "-43837000000"),
                ("free_cash_flow", "-37505000000"),
                ("net_income", "26891000000"),
                ("depreciation_and_amortization", "-1754000000"),
                ("cash_dividends_paid", "0"),
            ],
        },
        Row {
            period: "2025-09-30",
            values: &[
                ("operating_cashflow", "46266000000"),
                ("capital_expenditures", "-15415000000"),
                ("free_cash_flow", "30851000000"),
                ("net_income", "20006000000"),
                ("depreciation_and_amortization", "7757000000"),
                ("cash_dividends_paid", "-16663000000"),
            ],
        },
    ],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2026-09-30",
            "change_in_working_capital",
            Some("1326000000"),
        ),
        (
            "2026-09-30",
            "repurchase_of_capital_stock",
            Some("-4103000000"),
        ),
        (
            "2026-06-30",
            "change_in_working_capital",
            Some("13319000000"),
        ),
        (
            "2026-06-30",
            "repurchase_of_capital_stock",
            Some("-3499000000"),
        ),
        (
            "2026-03-31",
            "change_in_working_capital",
            Some("-33231000000"),
        ),
        (
            "2026-03-31",
            "repurchase_of_capital_stock",
            Some("-2400000000"),
        ),
        (
            "2025-12-31",
            "change_in_working_capital",
            Some("-3366000000"),
        ),
        ("2025-12-31", "repurchase_of_capital_stock", Some("0")),
        (
            "2025-09-30",
            "change_in_working_capital",
            Some("14576000000"),
        ),
        ("2025-09-30", "repurchase_of_capital_stock", Some("0")),
    ],
    added_rows: &[],
    dropped_periods: &[],
};

pub(super) const CASH_FLOW_TRAILING: Case = Case {
    symbol: "NVO",
    statement: Statement::CashFlow,
    period: Period::Trailing,
    currency: "DKK",
    cached: &[Row {
        period: "2026-09-30",
        values: &[
            ("operating_cashflow", "127325000000"),
            ("capital_expenditures", "-82356000000"),
            ("free_cash_flow", "44969000000"),
            ("net_income", "113177000000"),
            ("depreciation_and_amortization", "26458000000"),
            ("cash_dividends_paid", "-51896000000"),
        ],
    }],
    changes: &[
        // Not in the cache, which predates the fork mapping this field.
        (
            "2026-09-30",
            "change_in_working_capital",
            Some("-21952000000"),
        ),
        (
            "2026-09-30",
            "repurchase_of_capital_stock",
            Some("-10002000000"),
        ),
    ],
    added_rows: &[],
    dropped_periods: &[],
};
