use httpmock::Method::GET;
use httpmock::MockServer;
use paft::domain::ReportingPeriod;
use paft::money::{Currency, IsoCurrency, Money};
use url::Url;
use yfinance_rs::core::conversions::money_from_f64;
use yfinance_rs::{
    FinancialStatementRows, OptionLineItemExt, StatementPeriod, Ticker, YfClient, YfError,
};

fn fixture(endpoint: &str, symbol: &str) -> String {
    crate::common::fixture(endpoint, symbol, "json")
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

/* ---------------- statements ---------------- */

/// The `(period, value)` of a data ID's one observation in a fixture, for a period suffix.
fn single_observation(body: &str, data_id: &str, suffix: &str) -> (ReportingPeriod, Money) {
    let key = format!("{data_id}_{suffix}");
    let raw: serde_json::Value = serde_json::from_str(body).unwrap();
    let observations: Vec<&serde_json::Value> = raw["timeseries"]["result"]
        .as_array()
        .expect("timeseries fixture should contain results")
        .iter()
        .filter_map(|item| item[&key].as_array())
        .flatten()
        .collect();
    let [observation] = observations[..] else {
        panic!("fixture should hold one {key} observation; record with YF_RECORD=1 first");
    };
    let date = chrono::NaiveDate::parse_from_str(
        observation["asOfDate"].as_str().expect("asOfDate"),
        "%Y-%m-%d",
    )
    .expect("fixture asOfDate");
    let value = observation["restatedValue"]["raw"]
        .as_f64()
        .expect("fixture value");
    (
        ReportingPeriod::date(date).expect("fixture period"),
        money_from_f64(value, Currency::Iso(IsoCurrency::USD)).expect("fixture value"),
    )
}

/// Answers `sym`'s timeseries request with `body`, once, only if it asks for every
/// `{data_id}_{suffix}` and sends the crumb.
fn mock_timeseries<'a>(
    server: &'a MockServer,
    sym: &str,
    data_ids: &[&str],
    suffix: &str,
    body: &str,
) -> httpmock::Mock<'a> {
    server.mock(|when, then| {
        let when = data_ids.iter().fold(
            when.method(GET).path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            )),
            |when, data_id| when.query_param_includes("type", format!("{data_id}_{suffix}")),
        );
        when.query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    })
}

#[tokio::test]
async fn offline_ttm_statements_read_the_ttm_observations_of_one_response() {
    let sym = "GOOG";
    let body = fixture("timeseries_financial_statements_ttm", sym);
    // NetIncomeFromContinuingOperations and OperatingCashFlow.
    let (income_id, cashflow_id) = ("EQVHZ", "EQ9RO");
    let (income_period, net_income) = single_observation(&body, income_id, "TTM");
    let (cashflow_period, operating_cashflow) = single_observation(&body, cashflow_id, "TTM");

    let server = MockServer::start();
    let mock = mock_timeseries(&server, sym, &[income_id, cashflow_id], "TTM", &body);

    let statements = Ticker::new(&timeseries_client(&server), sym)
        .financial_statements(StatementPeriod::Ttm, None)
        .await
        .unwrap();

    mock.assert_calls(1);
    let income = statements.income_statement.first().expect("TTM income row");
    assert_eq!(income.period, income_period);
    assert_eq!(
        income.net_income_from_continuing_operations,
        Some(net_income.into())
    );
    let cashflow = statements.cashflow.first().expect("TTM cash flow row");
    assert_eq!(cashflow.period, cashflow_period);
    assert_eq!(cashflow.operating_cashflow, Some(operating_cashflow.into()));
}

#[tokio::test]
async fn offline_ttm_balance_sheet_is_empty_even_when_the_response_has_balance_sheet_data() {
    let sym = "TTMBALANCE";
    // Yahoo has no TTM balance sheet, so this response is not one it would send.
    let body = r#"{"timeseries": {"result": [{"meta": {}, "EQYZU_TTM": [
        {"asOfDate": "2026-06-30", "currencyCode": "USD", "restatedValue": {"raw": 1000}}
    ]}], "error": null}}"#;
    let server = MockServer::start();
    let mock = mock_timeseries(&server, sym, &[], "TTM", body);

    let statements = Ticker::new(&timeseries_client(&server), sym)
        .financial_statements(StatementPeriod::Ttm, None)
        .await
        .unwrap();

    mock.assert_calls(1);
    assert!(statements.balance_sheet.is_empty());
}

#[tokio::test]
async fn offline_statements_are_empty_when_yahoo_has_no_data() {
    let sym = "NODATA";
    let body = r#"{"timeseries": {"result": [], "error": null}}"#;
    let server = MockServer::start();
    let mock = mock_timeseries(&server, sym, &[], "12M", body);

    let statements = Ticker::new(&timeseries_client(&server), sym)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap();

    mock.assert_calls(1);
    assert_eq!(statements, FinancialStatementRows::default());
}

#[tokio::test]
async fn offline_annual_statements_are_the_rows_of_each_statement_in_one_response() {
    let sym = "GOOG";
    let body = fixture("timeseries_financial_statements_annual", sym);
    // TotalRevenue, TotalAssets and OperatingCashFlow, one statement each.
    let server = MockServer::start();
    let mock = mock_timeseries(&server, sym, &["EQT07", "EQYZU", "EQ9RO"], "12M", &body);

    let statements = Ticker::new(&timeseries_client(&server), sym)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap();

    mock.assert_calls(1);
    // Fiscal years are dates, which sort as text.
    let newest_first = |periods: Vec<String>| {
        let mut sorted = periods.clone();
        sorted.sort_by(|a, b| b.cmp(a));
        !periods.is_empty() && periods == sorted
    };
    let periods = |rows: Vec<&ReportingPeriod>| rows.iter().map(ToString::to_string).collect();
    assert!(newest_first(periods(
        statements
            .income_statement
            .iter()
            .map(|row| &row.period)
            .collect()
    )));
    assert!(newest_first(periods(
        statements
            .balance_sheet
            .iter()
            .map(|row| &row.period)
            .collect()
    )));
    assert!(newest_first(periods(
        statements.cashflow.iter().map(|row| &row.period).collect()
    )));
    assert!(statements.income_statement[0].total_revenue.is_some());
    assert!(statements.balance_sheet[0].total_assets.is_some());
    assert!(statements.cashflow[0].operating_cashflow.is_some());
}

#[tokio::test]
async fn offline_a_data_id_two_statements_read_fills_both_statements() {
    let sym = "SHARED";
    // NetIncomeAfterNonControllingMinorityInterests: the income statement's net income and the
    // cash flow statement's.
    let body = r#"{"timeseries": {"result": [{"meta": {}, "EQ7WE_12M": [
        {"asOfDate": "2025-12-31", "currencyCode": "USD", "restatedValue": {"raw": 500}}
    ]}], "error": null}}"#;
    let server = MockServer::start();
    let mock = mock_timeseries(&server, sym, &["EQ7WE"], "12M", body);

    let statements = Ticker::new(&timeseries_client(&server), sym)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap();

    mock.assert_calls(1);
    let net_income = Money::new(paft::Decimal::from(500), Currency::Iso(IsoCurrency::USD)).ok();
    assert_eq!(
        statements.income_statement[0].net_income,
        net_income.clone().map(Into::into)
    );
    assert_eq!(
        statements.cashflow[0].net_income,
        net_income.map(Into::into)
    );
}

#[tokio::test]
async fn offline_a_failed_request_is_an_error_not_empty_rows() {
    let sym = "FAILS";
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path(format!(
            "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
        ));
        then.status(404);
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
        .retry_enabled(false)
        .build()
        .unwrap();

    let result = Ticker::new(&client, sym)
        .financial_statements(StatementPeriod::Quarterly, None)
        .await;

    mock.assert_calls(1);
    assert!(
        matches!(result, Err(YfError::NotFound { .. })),
        "{result:?}"
    );
}

#[tokio::test]
async fn offline_a_currency_override_labels_every_statements_amounts() {
    let sym = "OVERRIDE";
    let body = r#"{"timeseries": {"result": [
        {"meta": {}, "EQT07_12M": [{"asOfDate": "2025-12-31", "currencyCode": "USD", "restatedValue": {"raw": 1000}}]},
        {"meta": {}, "EQYZU_12M": [{"asOfDate": "2025-12-31", "currencyCode": "USD", "restatedValue": {"raw": 2000}}]},
        {"meta": {}, "EQ9RO_12M": [{"asOfDate": "2025-12-31", "currencyCode": "USD", "restatedValue": {"raw": 300}}]}
    ], "error": null}}"#;
    let server = MockServer::start();
    mock_timeseries(&server, sym, &[], "12M", body);
    let gbp = Currency::Iso(IsoCurrency::GBP);

    let statements = Ticker::new(&timeseries_client(&server), sym)
        .financial_statements(StatementPeriod::Annual, Some(gbp.clone()))
        .await
        .unwrap();

    let currency = |money: Option<&Money>| money.map(|money| money.currency().clone());
    assert_eq!(
        currency(statements.income_statement[0].total_revenue.value()),
        Some(gbp.clone())
    );
    assert_eq!(
        currency(statements.balance_sheet[0].total_assets.value()),
        Some(gbp.clone())
    );
    assert_eq!(
        currency(statements.cashflow[0].operating_cashflow.value()),
        Some(gbp)
    );
}

/* ---------------- earnings ---------------- */

#[tokio::test]
async fn offline_earnings_uses_recorded_fixture() {
    // Use AMZN for earnings (record first)
    let sym = "AMZN";
    let server = MockServer::start();

    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!("/v10/finance/quoteSummary/{sym}"))
            .query_param("modules", "earnings")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(fixture("fundamentals_api_earnings", sym));
    });

    let client = YfClient::builder()
        .base_quote_api(
            Url::parse(&format!("{}/v10/finance/quoteSummary/", server.base_url())).unwrap(),
        )
        ._preauth("cookie", "crumb")
        .build()
        .unwrap();

    let t = Ticker::new(&client, sym);
    let e = t.earnings(None).await.unwrap();

    mock.assert();
    assert!(
        !e.yearly.is_empty() || !e.quarterly.is_empty() || !e.quarterly_eps.is_empty(),
        "record with YF_RECORD=1 first"
    );
}

/* ---------------- calendar ---------------- */

#[tokio::test]
async fn offline_calendar_uses_recorded_fixture() {
    // Use META for calendarEvents (record first)
    let sym = "META";
    let server = MockServer::start();

    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!("/v10/finance/quoteSummary/{sym}"))
            .query_param("modules", "calendarEvents")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(fixture("fundamentals_api_calendarEvents", sym));
    });

    let client = YfClient::builder()
        .base_quote_api(
            Url::parse(&format!("{}/v10/finance/quoteSummary/", server.base_url())).unwrap(),
        )
        ._preauth("cookie", "crumb")
        .build()
        .unwrap();

    let t = Ticker::new(&client, sym);
    let cal = t.calendar().await.unwrap();

    mock.assert();
    assert!(
        !cal.earnings_dates.is_empty()
            || cal.ex_dividend_date.is_some()
            || cal.dividend_payment_date.is_some(),
        "record with YF_RECORD=1 first"
    );
}
