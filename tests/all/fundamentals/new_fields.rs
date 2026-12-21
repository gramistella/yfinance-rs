use httpmock::Method::GET;
use httpmock::MockServer;
use paft::fundamentals::statements::{
    BalanceSheetRow, CashflowRow, IncomeStatementRow, MaturitySchedule,
};
use paft::money::{Currency, IsoCurrency, Money, Price, QuantityAmount};
use serde_json::json;
use url::Url;
use yfinance_rs::{FundamentalsBuilder, OptionLineItemExt, StatementPeriod, Ticker, YfClient};

const USD: Option<Currency> = Some(Currency::Iso(IsoCurrency::USD));

fn date_from_ts(timestamp: i64) -> chrono::NaiveDate {
    chrono::DateTime::from_timestamp(timestamp, 0)
        .unwrap()
        .date_naive()
}

fn timeseries_client(server: &MockServer) -> YfClient {
    YfClient::builder()
        .base_timeseries(
            Url::parse(&format!(
                "{}/ws/fundamentals-timeseries/v1/finance/timeseries/",
                server.base_url()
            ))
            .unwrap(),
        )
        ._preauth("cookie", "crumb")
        .build()
        .unwrap()
}

fn mock_timeseries<'a>(server: &'a MockServer, symbol: &str, body: &str) -> httpmock::Mock<'a> {
    let body = body.to_string();
    server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{symbol}"
            ))
            .query_param_exists("type");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    })
}

/// A timeseries response with one item per `(type, observations)`. Each observation is
/// `(asOfDate, value)`, sent as `restatedValue.raw` like Morningstar's types.
fn timeseries_body(items: &[(&str, &[(&str, i64)])]) -> String {
    let result: Vec<_> = items
        .iter()
        .map(|(key, observations)| {
            let values: Vec<_> = observations
                .iter()
                .map(|(date, value)| {
                    json!({"asOfDate": date, "currencyCode": "USD", "restatedValue": {"raw": value}})
                })
                .collect();
            let mut item = serde_json::Map::new();
            item.insert("meta".into(), json!({"type": [key]}));
            item.insert((*key).into(), values.into());
            serde_json::Value::Object(item)
        })
        .collect();
    json!({"timeseries": {"result": result, "error": null}}).to_string()
}

fn usd(value: i64) -> Money {
    Money::new(paft::Decimal::from(value), Currency::Iso(IsoCurrency::USD))
        .expect("known-good USD literal")
}

fn gbp(value: i64) -> Money {
    Money::new(paft::Decimal::from(value), Currency::Iso(IsoCurrency::GBP))
        .expect("known-good GBP literal")
}

fn shares(value: i64) -> QuantityAmount {
    QuantityAmount::from_decimal(paft::Decimal::from(value)).unwrap()
}

async fn annual_income(server: &MockServer, symbol: &str, body: &str) -> Vec<IncomeStatementRow> {
    let mock = mock_timeseries(server, symbol, body);
    let rows = Ticker::new(&timeseries_client(server), symbol)
        .financial_statements(StatementPeriod::Annual, USD)
        .await
        .unwrap()
        .income_statement;
    mock.assert();
    rows
}

async fn annual_balance_sheet(
    server: &MockServer,
    symbol: &str,
    body: &str,
) -> Vec<BalanceSheetRow> {
    let mock = mock_timeseries(server, symbol, body);
    let rows = Ticker::new(&timeseries_client(server), symbol)
        .financial_statements(StatementPeriod::Annual, USD)
        .await
        .unwrap()
        .balance_sheet;
    mock.assert();
    rows
}

async fn annual_cashflow(server: &MockServer, symbol: &str, body: &str) -> Vec<CashflowRow> {
    let mock = mock_timeseries(server, symbol, body);
    let rows = Ticker::new(&timeseries_client(server), symbol)
        .financial_statements(StatementPeriod::Annual, USD)
        .await
        .unwrap()
        .cashflow;
    mock.assert();
    rows
}

fn row_for<'a, T>(rows: &'a [T], period: &str, row_period: impl Fn(&T) -> String) -> &'a T {
    rows.iter()
        .find(|row| row_period(row) == period)
        .unwrap_or_else(|| panic!("row for {period} should be present"))
}

#[tokio::test]
async fn calendar_maps_dividend_dates_to_distinct_paft_fields() {
    let server = MockServer::start();
    let symbol = "DIVS";

    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!("/v10/finance/quoteSummary/{symbol}"))
            .query_param("modules", "calendarEvents")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(crate::common::fixture(
                "fundamentals_api_calendarEvents",
                symbol,
                "json",
            ));
    });

    let client = YfClient::builder()
        .base_quote_api(
            Url::parse(&format!("{}/v10/finance/quoteSummary/", server.base_url())).unwrap(),
        )
        ._preauth("cookie", "crumb")
        .build()
        .unwrap();

    let ticker = Ticker::new(&client, symbol);
    let calendar = ticker.calendar().await.unwrap();

    mock.assert();
    assert_eq!(calendar.ex_dividend_date, Some(date_from_ts(1_758_499_200)));
    assert_eq!(
        calendar.dividend_payment_date,
        Some(date_from_ts(1_759_104_000))
    );
}

/* ---------------- requests ---------------- */

/// Answers `symbol`'s timeseries request with an empty result only if it asks for exactly
/// `types`, with a crumb and without `merge` and `padTimeSeries`.
fn mock_exact_types<'a>(server: &'a MockServer, symbol: &str, types: &str) -> httpmock::Mock<'a> {
    server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{symbol}"
            ))
            .query_param("symbol", symbol)
            .query_param("type", types)
            .query_param("crumb", "crumb")
            .query_param_exists("period1")
            .query_param_exists("period2")
            // Yahoo's own page sends both, and `padTimeSeries` drops values.
            .query_param_missing("merge")
            .query_param_missing("padTimeSeries");
        then.status(200)
            .header("content-type", "application/json")
            .body(r#"{"timeseries": {"result": [], "error": null}}"#);
    })
}

const INCOME_DATA_IDS: &str = "EQT07,EQ8Y4,EQ46Q,EQIEA,EQQWX,EQ7WE,EQVHZ,EQGH5,EQUVT,EQHQA,EQAKX,EQNHK,EQO2Y,EQYSV,EQF0Z,EQZU4,EQC28,EQDM0,EQYDI,EQ41Y,EQ2LG,EQWH1,EQYWG,EQTCY,EQFK8,EQAFC,EQ4ZG";
const BALANCE_DATA_IDS: &str = "EQYZU,EQRG7,EQTCA,EQ1HC,EQVX1,EQWXW,EQW4W,EQJGY,EQIPG,EQRIO,EQCAM,EQGNO,EQVQ9,EQHUP,EQ7Y2,EQF4K,EQNFD,EQ4VM,EQBSX,EQ01L,EQ20R,EQZSD,EQDS8,EQ4YW,EQGV8,EQ5MV,EQOUC,EQDDR,EQHP2,EQH7L,EQMWL,EQ253,EQ7H7,EQA37,EQ15C,EQ07R,EQ5WT,EQH7Q,EQIZJ,EQYA3";
/// The cash flow statement's data IDs that the income statement doesn't read: net income
/// (EQ7WE), D&A (EQ41Y) and stock-based compensation (EQ2LG) are in `INCOME_DATA_IDS`.
const CASHFLOW_ONLY_DATA_IDS: &str =
    "EQ9RO,EQUZ0,EQJ61,EQQUA,EQB2X,EQXNQ,EQDIO,EQKUL,EQNTP,EQ7WB,EQ2GM,EQX6C,EQR84";

/// The `type` value of a request for `data_ids` of a period suffix, such as `12M`.
fn requested_types(data_ids: &[&str], suffix: &str) -> String {
    data_ids
        .iter()
        .flat_map(|ids| ids.split(','))
        .map(|id| format!("{id}_{suffix}"))
        .collect::<Vec<_>>()
        .join(",")
}

#[tokio::test]
async fn a_period_is_one_request_for_each_data_id_of_the_three_statements_once() {
    let server = MockServer::start();
    let symbol = "TYPES";
    let mock = mock_exact_types(
        &server,
        symbol,
        &requested_types(
            &[INCOME_DATA_IDS, BALANCE_DATA_IDS, CASHFLOW_ONLY_DATA_IDS],
            "12M",
        ),
    );

    Ticker::new(&timeseries_client(&server), symbol)
        .financial_statements(StatementPeriod::Annual, USD)
        .await
        .unwrap();

    mock.assert_calls(1);
}

#[tokio::test]
async fn quarterly_statements_request_the_quarterly_suffix() {
    let server = MockServer::start();
    let symbol = "QUARTERS";
    let mock = mock_exact_types(
        &server,
        symbol,
        &requested_types(
            &[INCOME_DATA_IDS, BALANCE_DATA_IDS, CASHFLOW_ONLY_DATA_IDS],
            "3M",
        ),
    );

    Ticker::new(&timeseries_client(&server), symbol)
        .financial_statements(StatementPeriod::Quarterly, USD)
        .await
        .unwrap();

    mock.assert_calls(1);
}

#[tokio::test]
async fn ttm_statements_request_no_balance_sheet_data_ids() {
    let server = MockServer::start();
    let symbol = "TTM";
    let mock = mock_exact_types(
        &server,
        symbol,
        &requested_types(&[INCOME_DATA_IDS, CASHFLOW_ONLY_DATA_IDS], "TTM"),
    );

    Ticker::new(&timeseries_client(&server), symbol)
        .financial_statements(StatementPeriod::Ttm, None)
        .await
        .unwrap();

    mock.assert_calls(1);
}

/* ---------------- observations ---------------- */

#[tokio::test]
async fn observations_are_matched_to_periods_by_as_of_date() {
    let server = MockServer::start();
    // Timestamps list the periods oldest first, while the values come newest first.
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": {},
          "timestamp": [1727654400, 1759190400],
          "EQT07_12M": [
            {"asOfDate": "2025-09-30", "restatedValue": {"raw": 2000}},
            {"asOfDate": "2024-09-30", "restatedValue": {"raw": 1000}}
          ]
        }],
        "error": null
      }
    }"#;

    let rows = annual_income(&server, "ASOFDATE", body).await;

    let revenue = |period| {
        row_for(&rows, period, |row| row.period.to_string())
            .total_revenue
            .value()
            .cloned()
    };
    assert_eq!(revenue("2024-09-30"), Some(usd(1000)));
    assert_eq!(revenue("2025-09-30"), Some(usd(2000)));
}

#[tokio::test]
async fn observations_without_as_of_date_are_dropped() {
    let server = MockServer::start();
    let symbol = "NODATE";
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": {},
          "timestamp": [1727654400],
          "EQT07_12M": [{"restatedValue": {"raw": 1000}}]
        }],
        "error": null
      }
    }"#;
    let mock = mock_timeseries(&server, symbol, body);

    let rows = FundamentalsBuilder::new(&timeseries_client(&server), symbol)
        .financial_statements(StatementPeriod::Annual, USD)
        .await
        .unwrap()
        .income_statement;

    mock.assert();
    assert!(rows.is_empty());
}

/// The revenue read from one `EQT07_12M` observation, given its value fields as JSON.
async fn revenue_from_observation(value_fields: &str) -> Option<Money> {
    let server = MockServer::start();
    let body = format!(
        r#"{{"timeseries": {{"result": [{{"meta": {{}}, "EQT07_12M": [{{"asOfDate": "2024-09-30", {value_fields}}}]}}], "error": null}}}}"#
    );
    let rows = annual_income(&server, "VALUES", &body).await;
    rows.first()
        .and_then(|row| row.total_revenue.value().cloned())
}

#[tokio::test]
async fn restated_value_is_read_before_reported_value() {
    let revenue = revenue_from_observation(
        r#""restatedValue": {"raw": 1100}, "reportedValue": {"raw": 1000}"#,
    )
    .await;

    assert_eq!(revenue, Some(usd(1100)));
}

#[tokio::test]
async fn reported_value_is_read_when_restated_value_is_null_or_absent() {
    let null_restated = revenue_from_observation(
        r#""restatedValue": {"raw": null}, "reportedValue": {"raw": 1000}"#,
    )
    .await;
    let no_restated = revenue_from_observation(r#""reportedValue": {"raw": 1000}"#).await;

    assert_eq!(null_restated, Some(usd(1000)));
    assert_eq!(no_restated, Some(usd(1000)));
}

#[tokio::test]
async fn invalid_restated_value_is_not_replaced_by_reported_value() {
    let revenue = revenue_from_observation(
        r#""restatedValue": {"raw": "not-a-number"}, "reportedValue": {"raw": 1000}"#,
    )
    .await;

    assert_eq!(revenue, None);
}

#[tokio::test]
async fn zero_restated_value_is_a_value() {
    let revenue =
        revenue_from_observation(r#""restatedValue": {"raw": 0}, "reportedValue": {"raw": 1000}"#)
            .await;

    assert_eq!(revenue, Some(usd(0)));
}

#[tokio::test]
async fn observations_without_a_value_create_no_rows() {
    let server = MockServer::start();
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": {},
          "EQT07_12M": [{"asOfDate": "2024-09-30", "restatedValue": {"raw": null}}],
          "EQ7WE_12M": [{"asOfDate": "2024-09-30", "reportedValue": {}}],
          "EQQWX_12M": [{"asOfDate": "2024-09-30"}]
        }],
        "error": null
      }
    }"#;

    assert!(annual_income(&server, "EMPTYRAW", body).await.is_empty());
}

#[tokio::test]
async fn income_statement_accepts_timeseries_items_without_meta() {
    let server = MockServer::start();
    let body = r#"{
      "timeseries": {
        "result": [
          {"EQT07_12M": [{"asOfDate": "2024-09-30", "restatedValue": {"raw": 1000}}]}
        ],
        "error": null
      }
    }"#;

    let rows = annual_income(&server, "NOMETA", body).await;

    assert_eq!(rows[0].total_revenue, Some(usd(1000).into()));
}

#[tokio::test]
async fn income_statement_skips_metadata_only_timeseries_items() {
    let server = MockServer::start();
    let symbol = "METADATAONLY";
    let body = r#"{
      "timeseries": {
        "result": [
          { "meta": { "symbol": ["AAPL"], "type": ["EQC28_12M"] } },
          {"meta": {}, "EQT07_12M": [{"asOfDate": "2024-09-30", "restatedValue": {"raw": 1000}}]}
        ],
        "error": null
      }
    }"#;
    let mock = mock_timeseries(&server, symbol, body);

    let rows = FundamentalsBuilder::new(&timeseries_client(&server), symbol)
        .financial_statements(StatementPeriod::Annual, USD)
        .await
        .unwrap()
        .income_statement;

    mock.assert();
    assert_eq!(rows[0].total_revenue, Some(usd(1000).into()));
}

#[tokio::test]
async fn income_statement_preserves_large_integer_statement_values() {
    let server = MockServer::start();
    let exact = 9_007_199_254_740_993_i64;
    let body = timeseries_body(&[("EQT07_12M", &[("2024-09-30", exact)])]);

    let rows = annual_income(&server, "BIG", &body).await;

    assert_eq!(rows[0].total_revenue, Some(usd(exact).into()));
}

#[tokio::test]
async fn income_statement_processes_all_fields_in_grouped_timeseries_item() {
    let server = MockServer::start();
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": {},
          "EQT07_12M": [{"asOfDate": "2024-09-30", "restatedValue": {"raw": 1000}}],
          "EQ7WE_12M": [{"asOfDate": "2024-09-30", "restatedValue": {"raw": 250}}]
        }],
        "error": null
      }
    }"#;

    let rows = annual_income(&server, "GROUPED", body).await;

    assert_eq!(rows[0].total_revenue, Some(usd(1000).into()));
    assert_eq!(rows[0].net_income, Some(usd(250).into()));
}

/* ---------------- income statement ---------------- */

#[tokio::test]
async fn income_statement_maps_each_type_to_its_paft_field() {
    let server = MockServer::start();
    let date = "2024-09-30";
    // Yahoo sends cost of revenue, interest expense, tax provision, R&D and SG&A as
    // negative expenses; the fork passes them through unchanged.
    let body = timeseries_body(&[
        ("EQT07_12M", &[(date, 1)]),
        ("EQ8Y4_12M", &[(date, -2)]),
        ("EQ46Q_12M", &[(date, 3)]),
        ("EQIEA_12M", &[(date, 4)]),
        ("EQQWX_12M", &[(date, 5)]),
        ("EQ7WE_12M", &[(date, 6)]),
        ("EQVHZ_12M", &[(date, 7)]),
        ("EQHQA_12M", &[(date, 8)]),
        ("EQC28_12M", &[(date, -9)]),
        ("EQYDI_12M", &[(date, -10)]),
        ("EQAFC_12M", &[(date, 12)]),
        ("EQAKX_12M", &[(date, 13)]),
        ("EQNHK_12M", &[(date, 14)]),
        ("EQ2LG_12M", &[(date, 15)]),
        ("EQWH1_12M", &[(date, -16)]),
        ("EQYWG_12M", &[(date, -17)]),
        ("EQTCY_12M", &[(date, 18)]),
        ("EQFK8_12M", &[(date, 19)]),
        ("EQGH5_12M", &[(date, 20)]),
        ("EQUVT_12M", &[(date, 21)]),
        ("EQO2Y_12M", &[(date, -22)]),
        ("EQYSV_12M", &[(date, 23)]),
        ("EQF0Z_12M", &[(date, 24)]),
        ("EQZU4_12M", &[(date, 25)]),
    ]);

    let rows = annual_income(&server, "INCOME", &body).await;

    let row = &rows[0];
    assert_eq!(row.total_revenue, Some(usd(1).into()));
    assert_eq!(row.cost_of_revenue, Some(usd(-2).into()));
    assert_eq!(row.gross_profit, Some(usd(3).into()));
    assert_eq!(row.operating_income, Some(usd(4).into()));
    assert_eq!(row.ebit, Some(usd(5).into()));
    assert_eq!(row.net_income, Some(usd(6).into()));
    assert_eq!(
        row.net_income_from_continuing_operations,
        Some(usd(7).into())
    );
    assert_eq!(row.normalized_net_income, Some(usd(8).into()));
    assert_eq!(row.interest_expense, Some(usd(-9).into()));
    assert_eq!(row.income_tax_expense, Some(usd(-10).into()));
    assert_eq!(row.diluted_average_shares, Some(shares(12).into()));
    assert_eq!(row.total_unusual_items, Some(usd(13).into()));
    assert_eq!(row.tax_effect_of_unusual_items, Some(usd(14).into()));
    assert_eq!(row.stock_based_compensation, Some(usd(15).into()));
    assert_eq!(row.research_and_development, Some(usd(-16).into()));
    assert_eq!(
        row.selling_general_and_administrative,
        Some(usd(-17).into())
    );
    assert_eq!(row.interest_income, Some(usd(18).into()));
    assert_eq!(row.net_interest_income, Some(usd(19).into()));
    assert_eq!(
        row.net_income_including_noncontrolling_interests,
        Some(usd(20).into())
    );
    assert_eq!(row.net_income_common_stockholders, Some(usd(21).into()));
    // The irregular items keep Yahoo's sign: an expense is negative.
    assert_eq!(row.irregular_income_expenses, Some(usd(-22).into()));
    assert_eq!(row.net_investment_income, Some(usd(23).into()));
    assert_eq!(row.dividend_and_investment_income, Some(usd(24).into()));
    assert_eq!(
        row.income_from_associates_and_joint_ventures,
        Some(usd(25).into())
    );
}

#[tokio::test]
async fn income_statement_depreciation_is_the_cash_flow_add_back_as_sent() {
    let server = MockServer::start();
    let body = timeseries_body(&[("EQ41Y_12M", &[("2024-09-30", 11)])]);

    let rows = annual_income(&server, "INCOMEDA", &body).await;

    assert_eq!(rows[0].depreciation_and_amortization, Some(usd(11).into()));
}

#[tokio::test]
async fn income_statement_tax_rate_is_the_ratio_yahoo_sends() {
    let server = MockServer::start();
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": {},
          "EQ4ZG_12M": [{"asOfDate": "2024-09-30", "currencyCode": "USD", "restatedValue": {"raw": 0.168}}]
        }],
        "error": null
      }
    }"#;

    let rows = annual_income(&server, "TAXRATE", body).await;

    assert_eq!(
        rows[0].tax_rate,
        Some(paft::Decimal::from_str_exact("0.168").unwrap().into())
    );
}

// Yahoo tags share counts with a `currencyCode`. Here the shares come first and say USD while
// every amount says GBP, so the statement currency is GBP only if shares are not currency evidence.
#[tokio::test]
async fn income_statement_diluted_average_shares_currency_tag_does_not_set_statement_currency() {
    let server = MockServer::start();
    let symbol = "SHARESUSD";
    let body = r#"{
      "timeseries": {
        "result": [
          {"meta": {}, "EQAFC_12M": [{"asOfDate": "2024-09-30", "currencyCode": "USD", "restatedValue": {"raw": 1500000.5}}]},
          {"meta": {}, "EQHQA_12M": [{"asOfDate": "2024-09-30", "currencyCode": "GBP", "restatedValue": {"raw": 900}}]}
        ],
        "error": null
      }
    }"#;
    let mock = mock_timeseries(&server, symbol, body);

    let rows = FundamentalsBuilder::new(&timeseries_client(&server), symbol)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap()
        .income_statement;

    mock.assert();
    let row = &rows[0];
    assert_eq!(row.normalized_net_income, Some(gbp(900).into()));
    assert_eq!(
        row.diluted_average_shares,
        Some(
            QuantityAmount::from_decimal(paft::Decimal::new(15_000_005, 1))
                .unwrap()
                .into()
        )
    );
}

#[tokio::test]
async fn income_statement_omits_negative_diluted_average_shares() {
    let server = MockServer::start();
    let symbol = "NEGSHARES";
    let body = timeseries_body(&[
        ("EQAFC_12M", &[("2023-09-30", -5), ("2024-09-30", 2000)]),
        ("EQHQA_12M", &[("2023-09-30", 700)]),
    ]);
    let mock = mock_timeseries(&server, symbol, &body);

    let rows = FundamentalsBuilder::new(&timeseries_client(&server), symbol)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap()
        .income_statement;

    mock.assert();
    let shares_in = |period| {
        row_for(&rows, period, |row| row.period.to_string())
            .diluted_average_shares
            .value()
            .cloned()
    };
    assert_eq!(shares_in("2023-09-30"), None);
    assert_eq!(shares_in("2024-09-30"), Some(shares(2000)));
}

#[tokio::test]
async fn interest_expense_net_of_capitalized_interest_wins_over_interest_expense_cost_of_revenue() {
    let server = MockServer::start();
    // Both orders, because the items of a response arrive in any order.
    let body = timeseries_body(&[
        ("EQDM0_12M", &[("2024-12-31", -300)]),
        ("EQC28_12M", &[("2024-12-31", -30), ("2025-12-31", -40)]),
        ("EQDM0_12M", &[("2025-12-31", -400)]),
    ]);

    let rows = annual_income(&server, "INTEREST", &body).await;

    let interest_expense = |period| {
        row_for(&rows, period, |row| row.period.to_string())
            .interest_expense
            .value()
            .cloned()
    };
    assert_eq!(interest_expense("2024-12-31"), Some(usd(-30)));
    assert_eq!(interest_expense("2025-12-31"), Some(usd(-40)));
}

#[tokio::test]
async fn interest_expense_cost_of_revenue_fills_periods_without_interest_expense_net_of_capitalized_interest()
 {
    let server = MockServer::start();
    let body = timeseries_body(&[
        ("EQC28_12M", &[("2025-12-31", -40)]),
        ("EQDM0_12M", &[("2024-12-31", -300), ("2025-12-31", -400)]),
    ]);

    let rows = annual_income(&server, "BANKINTEREST", &body).await;

    let interest_expense = |period| {
        row_for(&rows, period, |row| row.period.to_string())
            .interest_expense
            .value()
            .cloned()
    };
    assert_eq!(interest_expense("2024-12-31"), Some(usd(-300)));
    assert_eq!(interest_expense("2025-12-31"), Some(usd(-40)));
}

/* ---------------- balance sheet ---------------- */

#[tokio::test]
async fn balance_sheet_maps_each_type_to_its_paft_field() {
    let server = MockServer::start();
    let date = "2025-06-30";
    let body = timeseries_body(&[
        ("EQYZU_12M", &[(date, 1)]),
        ("EQRG7_12M", &[(date, 2)]),
        ("EQTCA_12M", &[(date, 3)]),
        ("EQWXW_12M", &[(date, 4)]),
        ("EQW4W_12M", &[(date, 5)]),
        ("EQJGY_12M", &[(date, 6)]),
        ("EQRIO_12M", &[(date, 7)]),
        ("EQCAM_12M", &[(date, 8)]),
        ("EQGNO_12M", &[(date, 9)]),
        ("EQVQ9_12M", &[(date, 10)]),
        ("EQHUP_12M", &[(date, 11)]),
        ("EQF4K_12M", &[(date, 12)]),
        ("EQNFD_12M", &[(date, 13)]),
        ("EQ4VM_12M", &[(date, 14)]),
        ("EQBSX_12M", &[(date, 15)]),
        ("EQ01L_12M", &[(date, 16)]),
        ("EQIZJ_12M", &[(date, 17)]),
        ("EQZSD_12M", &[(date, -18)]),
        ("EQDS8_12M", &[(date, -19)]),
        ("EQ4YW_12M", &[(date, 20)]),
        ("EQYA3_12M", &[(date, 21)]),
        ("EQ1HC_12M", &[(date, 22)]),
        ("EQVX1_12M", &[(date, 23)]),
        ("EQ20R_12M", &[(date, 24)]),
    ]);

    let rows = annual_balance_sheet(&server, "BALANCE", &body).await;

    let row = &rows[0];
    assert_eq!(row.total_assets, Some(usd(1).into()));
    assert_eq!(row.total_liabilities, Some(usd(2).into()));
    assert_eq!(row.total_equity, Some(usd(3).into()));
    assert_eq!(row.cash, Some(usd(4).into()));
    assert_eq!(row.long_term_debt, Some(usd(5).into()));
    assert_eq!(row.current_debt, Some(usd(6).into()));
    assert_eq!(row.total_debt, Some(usd(7).into()));
    assert_eq!(row.cash_and_short_term_investments, Some(usd(8).into()));
    assert_eq!(row.current_assets, Some(usd(9).into()));
    assert_eq!(row.current_liabilities, Some(usd(10).into()));
    assert_eq!(row.accounts_receivable, Some(usd(11).into()));
    assert_eq!(row.inventory, Some(usd(12).into()));
    assert_eq!(row.accounts_payable, Some(usd(13).into()));
    assert_eq!(row.net_property_plant_equipment, Some(usd(14).into()));
    assert_eq!(row.goodwill, Some(usd(15).into()));
    assert_eq!(row.intangible_assets, Some(usd(16).into()));
    assert_eq!(row.shares_outstanding, Some(17.into()));
    assert_eq!(row.working_capital, Some(usd(-18).into()));
    assert_eq!(row.tangible_book_value, Some(usd(-19).into()));
    assert_eq!(row.invested_capital, Some(usd(20).into()));
    assert_eq!(row.treasury_shares, Some(21.into()));
    assert_eq!(row.common_stock_equity, Some(usd(22).into()));
    assert_eq!(row.minority_interest, Some(usd(23).into()));
    assert_eq!(row.retained_earnings, Some(usd(24).into()));
}

fn schedule(parts: [Option<i64>; 7]) -> MaturitySchedule {
    let [year_1, year_2, year_3, year_4, year_5, beyond, total] = parts.map(|part| part.map(usd));
    MaturitySchedule {
        year_1,
        year_2,
        year_3,
        year_4,
        year_5,
        beyond,
        total,
    }
}

#[tokio::test]
async fn maturity_schedules_map_each_data_id_to_its_part() {
    let server = MockServer::start();
    let date = "2025-12-31";
    // The total first, because the items of a response arrive in any order.
    let body = timeseries_body(&[
        ("EQMWL_12M", &[(date, 7)]),
        ("EQGV8_12M", &[(date, 1)]),
        ("EQ5MV_12M", &[(date, 2)]),
        ("EQOUC_12M", &[(date, 3)]),
        ("EQDDR_12M", &[(date, 4)]),
        ("EQHP2_12M", &[(date, 5)]),
        ("EQH7L_12M", &[(date, 6)]),
        ("EQH7Q_12M", &[(date, 17)]),
        ("EQ253_12M", &[(date, 11)]),
        ("EQ7H7_12M", &[(date, 12)]),
        ("EQA37_12M", &[(date, 13)]),
        ("EQ15C_12M", &[(date, 14)]),
        ("EQ07R_12M", &[(date, 15)]),
        ("EQ5WT_12M", &[(date, 16)]),
    ]);

    let rows = annual_balance_sheet(&server, "MATURITIES", &body).await;

    let row = &rows[0];
    assert_eq!(
        row.debt_maturities,
        Some(schedule([1, 2, 3, 4, 5, 6, 7].map(Some)).into())
    );
    assert_eq!(
        row.operating_lease_maturities,
        Some(schedule([11, 12, 13, 14, 15, 16, 17].map(Some)).into())
    );
}

#[tokio::test]
async fn maturity_schedule_keeps_missing_parts_missing() {
    let server = MockServer::start();
    let body = timeseries_body(&[
        ("EQH7L_12M", &[("2025-12-31", 6)]),
        ("EQGV8_12M", &[("2025-12-31", 0)]),
    ]);

    let rows = annual_balance_sheet(&server, "SOMEPARTS", &body).await;

    assert_eq!(
        rows[0].debt_maturities,
        Some(schedule([Some(0), None, None, None, None, Some(6), None]).into())
    );
}

#[tokio::test]
async fn maturity_schedules_are_missing_without_any_part() {
    let server = MockServer::start();
    let body = timeseries_body(&[
        ("EQYZU_12M", &[("2025-12-31", 1)]),
        ("EQGV8_12M", &[("2024-12-31", 2)]),
    ]);

    let rows = annual_balance_sheet(&server, "NOPARTS", &body).await;

    let row = row_for(&rows, "2025-12-31", |row| row.period.to_string());
    assert_eq!(row.debt_maturities, None);
    assert_eq!(row.operating_lease_maturities, None);
}

#[tokio::test]
async fn current_trade_receivables_win_over_all_trade_receivables() {
    let server = MockServer::start();
    // Both orders, because the items of a response arrive in any order.
    let body = timeseries_body(&[
        ("EQ7Y2_12M", &[("2024-12-31", 100)]),
        ("EQHUP_12M", &[("2024-12-31", 80), ("2025-12-31", 90)]),
        ("EQ7Y2_12M", &[("2025-12-31", 110)]),
    ]);

    let rows = annual_balance_sheet(&server, "RECEIVABLES", &body).await;

    let receivables = |period| {
        row_for(&rows, period, |row| row.period.to_string())
            .accounts_receivable
            .value()
            .cloned()
    };
    assert_eq!(receivables("2024-12-31"), Some(usd(80)));
    assert_eq!(receivables("2025-12-31"), Some(usd(90)));
}

#[tokio::test]
async fn all_trade_receivables_fill_periods_without_current_trade_receivables() {
    let server = MockServer::start();
    let body = timeseries_body(&[
        ("EQHUP_12M", &[("2025-12-31", 90)]),
        ("EQ7Y2_12M", &[("2024-12-31", 100), ("2025-12-31", 110)]),
    ]);

    let rows = annual_balance_sheet(&server, "BANK", &body).await;

    let receivables = |period| {
        row_for(&rows, period, |row| row.period.to_string())
            .accounts_receivable
            .value()
            .cloned()
    };
    assert_eq!(receivables("2024-12-31"), Some(usd(100)));
    assert_eq!(receivables("2025-12-31"), Some(usd(90)));
}

#[tokio::test]
async fn debt_and_capital_lease_obligations_win_over_total_debt() {
    let server = MockServer::start();
    // Both orders, because the items of a response arrive in any order.
    let body = timeseries_body(&[
        ("EQRIO_12M", &[("2024-12-31", 3500)]),
        ("EQIPG_12M", &[("2024-12-31", 500), ("2025-12-31", 520)]),
        ("EQRIO_12M", &[("2025-12-31", 3600)]),
    ]);

    let rows = annual_balance_sheet(&server, "BANKDEBT", &body).await;

    let total_debt = |period| {
        row_for(&rows, period, |row| row.period.to_string())
            .total_debt
            .value()
            .cloned()
    };
    assert_eq!(total_debt("2024-12-31"), Some(usd(500)));
    assert_eq!(total_debt("2025-12-31"), Some(usd(520)));
}

#[tokio::test]
async fn total_debt_fills_periods_without_debt_and_capital_lease_obligations() {
    let server = MockServer::start();
    let body = timeseries_body(&[
        ("EQIPG_12M", &[("2025-12-31", 520)]),
        ("EQRIO_12M", &[("2024-12-31", 3500), ("2025-12-31", 3600)]),
    ]);

    let rows = annual_balance_sheet(&server, "DEBT", &body).await;

    let total_debt = |period| {
        row_for(&rows, period, |row| row.period.to_string())
            .total_debt
            .value()
            .cloned()
    };
    assert_eq!(total_debt("2024-12-31"), Some(usd(3500)));
    assert_eq!(total_debt("2025-12-31"), Some(usd(520)));
}

/* ---------------- cash flow ---------------- */

#[tokio::test]
async fn cashflow_maps_each_type_to_its_paft_field() {
    let server = MockServer::start();
    let date = "2024-12-31";
    let body = timeseries_body(&[
        ("EQ9RO_12M", &[(date, 100)]),
        ("EQUZ0_12M", &[(date, 30)]),
        ("EQ7WE_12M", &[(date, 3)]),
        ("EQ41Y_12M", &[(date, 4)]),
        ("EQQUA_12M", &[(date, -5)]),
        ("EQ2LG_12M", &[(date, 6)]),
        ("EQB2X_12M", &[(date, -7)]),
        ("EQXNQ_12M", &[(date, -8)]),
        ("EQ2GM_12M", &[(date, -9)]),
        ("EQX6C_12M", &[(date, 10)]),
        ("EQJ61_12M", &[(date, -11)]),
        ("EQDIO_12M", &[(date, -12)]),
        ("EQKUL_12M", &[(date, -13)]),
        ("EQNTP_12M", &[(date, -14)]),
        ("EQ7WB_12M", &[(date, 15)]),
    ]);

    let rows = annual_cashflow(&server, "CASHFLOW", &body).await;

    let row = &rows[0];
    assert_eq!(row.operating_cashflow, Some(usd(100).into()));
    assert_eq!(row.capital_expenditures, Some(usd(30).into()));
    assert_eq!(row.net_income, Some(usd(3).into()));
    assert_eq!(row.depreciation_and_amortization, Some(usd(4).into()));
    assert_eq!(row.cash_dividends_paid, Some(usd(-5).into()));
    assert_eq!(row.stock_based_compensation, Some(usd(6).into()));
    assert_eq!(row.repurchase_of_capital_stock, Some(usd(-7).into()));
    assert_eq!(row.change_in_working_capital, Some(usd(-8).into()));
    assert_eq!(row.income_taxes_paid, Some(usd(-9).into()));
    assert_eq!(
        row.diluted_adjusted_funds_from_operations,
        Some(usd(10).into())
    );
    // Yahoo sends cash paid for acquisitions as a negative outflow; the fork passes it through.
    assert_eq!(row.purchase_of_business, Some(usd(-11).into()));
    // A gain is negative: it is reversed out of operating cash flow.
    assert_eq!(row.net_investment_income_adjustment, Some(usd(-12).into()));
    assert_eq!(
        row.dividend_and_interest_income_adjustment,
        Some(usd(-13).into())
    );
    assert_eq!(
        row.associates_and_joint_ventures_adjustment,
        Some(usd(-14).into())
    );
    assert_eq!(
        row.foreign_exchange_gain_loss_adjustment,
        Some(usd(15).into())
    );
}

#[tokio::test]
async fn diluted_affo_per_share_is_a_price_in_the_statement_currency() {
    let server = MockServer::start();
    let symbol = "AFFO";
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": {},
          "EQR84_12M": [{"asOfDate": "2025-12-31", "currencyCode": "GBP", "restatedValue": {"raw": 4.28}}]
        }],
        "error": null
      }
    }"#;
    let mock = mock_timeseries(&server, symbol, body);

    let rows = FundamentalsBuilder::new(&timeseries_client(&server), symbol)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap()
        .cashflow;

    mock.assert();
    assert_eq!(
        rows[0].diluted_adjusted_funds_from_operations_per_share,
        Some(
            Price::new(
                paft::Decimal::from_str_exact("4.28").unwrap(),
                Currency::Iso(IsoCurrency::GBP)
            )
            .into()
        )
    );
}

#[tokio::test]
async fn capital_expenditure_is_the_calculated_capex_as_sent() {
    let server = MockServer::start();
    let body = timeseries_body(&[("EQUZ0_12M", &[("2024-12-31", 30)])]);

    let rows = annual_cashflow(&server, "CAPEX", &body).await;

    assert_eq!(rows[0].capital_expenditures, Some(usd(30).into()));
}

#[tokio::test]
async fn free_cash_flow_is_operating_cash_flow_minus_calculated_capex() {
    let server = MockServer::start();
    let body = timeseries_body(&[
        ("EQ9RO_12M", &[("2024-12-31", 100)]),
        ("EQUZ0_12M", &[("2024-12-31", 30)]),
    ]);

    let rows = annual_cashflow(&server, "FCF", &body).await;

    assert_eq!(rows[0].free_cash_flow, Some(usd(70).into()));
}

#[tokio::test]
async fn equz0_and_eq41y_are_stored_as_sent_and_free_cash_flow_subtracts_capex() {
    let server = MockServer::start();
    let body = timeseries_body(&[
        ("EQ9RO_12M", &[("2024-12-31", 100)]),
        ("EQUZ0_12M", &[("2024-12-31", 30)]),
        ("EQ41Y_12M", &[("2024-12-31", 4)]),
    ]);

    let cashflow = annual_cashflow(&server, "SENTCF", &body).await;
    let income = annual_income(&server, "SENTIS", &body).await;

    assert_eq!(cashflow[0].capital_expenditures, Some(usd(30).into()));
    assert_eq!(
        cashflow[0].depreciation_and_amortization,
        Some(usd(4).into())
    );
    assert_eq!(income[0].depreciation_and_amortization, Some(usd(4).into()));
    assert_eq!(cashflow[0].free_cash_flow, Some(usd(70).into()));
}

#[tokio::test]
async fn free_cash_flow_is_missing_without_capex() {
    let server = MockServer::start();
    let body = timeseries_body(&[("EQ9RO_12M", &[("2024-12-31", 100)])]);

    let rows = annual_cashflow(&server, "NOCAPEX", &body).await;

    assert_eq!(rows[0].free_cash_flow, None);
}
