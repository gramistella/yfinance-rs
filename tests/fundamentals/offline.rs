use httpmock::Method::GET;
use httpmock::MockServer;
use paft::domain::ReportingPeriod;
use paft::fundamentals::statements::{BalanceSheetRow, IncomeStatementRow};
use paft::money::{Currency, IsoCurrency, Money};
use url::Url;
use yfinance_rs::core::conversions::{i64_to_date, money_from_f64};
use yfinance_rs::{FundamentalsBuilder, Ticker, YfClient};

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

/* ------------- income statement ------------- */

async fn assert_offline_income_maps_net_income_from_continuing_operations(
    sym: &str,
    quarterly: bool,
) {
    let prefix = if quarterly { "quarterly" } else { "annual" };
    let body = fixture(&format!("timeseries_income_statement_{prefix}"), sym);
    let expected = fixture_series_newest_first(&body, prefix, "NetIncomeFromContinuingOperations");
    assert!(
        !expected.is_empty(),
        "fixture lacks {prefix}NetIncomeFromContinuingOperations; record with YF_RECORD=1 first"
    );

    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param_includes("type", format!("{prefix}NetIncomeFromContinuingOperations"))
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(&body);
    });

    let response = FundamentalsBuilder::new(&timeseries_client(&server), sym)
        .income_statement_with_diagnostics(quarterly, None)
        .await
        .unwrap();

    mock.assert();
    assert!(
        response.diagnostics.is_empty(),
        "{:?}",
        response.diagnostics
    );
    let rows: Vec<IncomeStatementRow> = response.data;
    let actual: Vec<(ReportingPeriod, Money)> = rows
        .iter()
        .filter_map(|r| {
            Some((
                r.period.clone(),
                r.net_income_from_continuing_operations.clone()?,
            ))
        })
        .collect();
    assert_eq!(actual, expected);
}

#[tokio::test]
async fn offline_income_annual_maps_net_income_from_continuing_operations() {
    assert_offline_income_maps_net_income_from_continuing_operations("AAPL", false).await;
}

#[tokio::test]
async fn offline_income_quarterly_maps_net_income_from_continuing_operations() {
    assert_offline_income_maps_net_income_from_continuing_operations("AAPL", true).await;
}

async fn assert_offline_income_maps_cost_of_revenue_and_ebit(sym: &str, quarterly: bool) {
    let prefix = if quarterly { "quarterly" } else { "annual" };
    let body = fixture(&format!("timeseries_income_statement_{prefix}"), sym);
    let expected_cost_of_revenue = fixture_series_newest_first(&body, prefix, "CostOfRevenue");
    let expected_ebit = fixture_series_newest_first(&body, prefix, "EBIT");
    assert!(
        !expected_cost_of_revenue.is_empty() && !expected_ebit.is_empty(),
        "fixture lacks {prefix}CostOfRevenue or {prefix}EBIT; record with YF_RECORD=1 first"
    );
    // The fixture must tell these fields apart from their neighbours, or a mapping from the
    // wrong Yahoo field would pass.
    assert_ne!(
        expected_cost_of_revenue,
        fixture_series_newest_first(&body, prefix, "GrossProfit")
    );
    assert_ne!(
        expected_ebit,
        fixture_series_newest_first(&body, prefix, "OperatingIncome")
    );

    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param_includes("type", format!("{prefix}CostOfRevenue"))
            .query_param_includes("type", format!("{prefix}EBIT"))
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(&body);
    });

    let response = FundamentalsBuilder::new(&timeseries_client(&server), sym)
        .income_statement_with_diagnostics(quarterly, None)
        .await
        .unwrap();

    mock.assert();
    assert!(
        response.diagnostics.is_empty(),
        "{:?}",
        response.diagnostics
    );
    let rows: Vec<IncomeStatementRow> = response.data;
    let actual_cost_of_revenue: Vec<(ReportingPeriod, Money)> = rows
        .iter()
        .filter_map(|r| Some((r.period.clone(), r.cost_of_revenue.clone()?)))
        .collect();
    assert_eq!(actual_cost_of_revenue, expected_cost_of_revenue);
    let actual_ebit: Vec<(ReportingPeriod, Money)> = rows
        .iter()
        .filter_map(|r| Some((r.period.clone(), r.ebit.clone()?)))
        .collect();
    assert_eq!(actual_ebit, expected_ebit);
}

#[tokio::test]
async fn offline_income_annual_maps_cost_of_revenue_and_ebit() {
    assert_offline_income_maps_cost_of_revenue_and_ebit("GOOG", false).await;
}

#[tokio::test]
async fn offline_income_quarterly_maps_cost_of_revenue_and_ebit() {
    assert_offline_income_maps_cost_of_revenue_and_ebit("GOOG", true).await;
}

/* ---------------- balance sheet ---------------- */

/// `(period, value)` points of `{prefix}{field}` in a fixture,
/// newest first like statement rows.
fn fixture_series_newest_first(
    body: &str,
    prefix: &str,
    field: &str,
) -> Vec<(ReportingPeriod, Money)> {
    fixture_points_newest_first(body, prefix, field)
        .into_iter()
        .map(|(period, value)| {
            let money =
                money_from_f64(value, Currency::Iso(IsoCurrency::USD)).expect("fixture value");
            (period, money)
        })
        .collect()
}

fn fixture_points_newest_first(
    body: &str,
    prefix: &str,
    field: &str,
) -> Vec<(ReportingPeriod, f64)> {
    let key = format!("{prefix}{field}");
    let raw: serde_json::Value = serde_json::from_str(body).unwrap();
    let mut points: Vec<(i64, f64)> = raw["timeseries"]["result"]
        .as_array()
        .expect("timeseries fixture should contain results")
        .iter()
        .filter_map(|item| Some((item["timestamp"].as_array()?, item[&key].as_array()?)))
        .flat_map(|(timestamps, values)| {
            timestamps.iter().zip(values).filter_map(|(ts, value)| {
                Some((ts.as_i64()?, value["reportedValue"]["raw"].as_f64()?))
            })
        })
        .collect();
    points.sort_by_key(|(ts, _)| std::cmp::Reverse(*ts));
    points
        .into_iter()
        .map(|(ts, value)| {
            let period = ReportingPeriod::date(i64_to_date(ts).expect("fixture timestamp"))
                .expect("fixture period");
            (period, value)
        })
        .collect()
}

async fn assert_offline_balance_sheet_maps_current_debt(sym: &str, quarterly: bool) {
    let prefix = if quarterly { "quarterly" } else { "annual" };
    let body = fixture(&format!("timeseries_balance_sheet_{prefix}"), sym);
    let expected = fixture_series_newest_first(&body, prefix, "CurrentDebt");
    assert!(
        !expected.is_empty(),
        "fixture lacks {prefix}CurrentDebt; record with YF_RECORD=1 first"
    );

    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param_includes("type", format!("{prefix}CurrentDebt"))
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(&body);
    });

    let response = FundamentalsBuilder::new(&timeseries_client(&server), sym)
        .balance_sheet_with_diagnostics(quarterly, None)
        .await
        .unwrap();

    mock.assert();
    assert!(
        response.diagnostics.is_empty(),
        "{:?}",
        response.diagnostics
    );
    let rows: Vec<BalanceSheetRow> = response.data;
    let actual: Vec<(ReportingPeriod, Money)> = rows
        .iter()
        .filter_map(|r| Some((r.period.clone(), r.current_debt.clone()?)))
        .collect();
    assert_eq!(actual, expected);
}

#[tokio::test]
async fn offline_balance_sheet_annual_maps_current_debt() {
    assert_offline_balance_sheet_maps_current_debt("MSFT", false).await;
}

#[tokio::test]
async fn offline_balance_sheet_quarterly_maps_current_debt() {
    assert_offline_balance_sheet_maps_current_debt("MSFT", true).await;
}

async fn assert_offline_balance_sheet_maps_total_debt(sym: &str, quarterly: bool) {
    let prefix = if quarterly { "quarterly" } else { "annual" };
    let body = fixture(&format!("timeseries_balance_sheet_{prefix}"), sym);
    let expected = fixture_series_newest_first(&body, prefix, "TotalDebt");
    assert!(
        !expected.is_empty(),
        "fixture lacks {prefix}TotalDebt; record with YF_RECORD=1 first"
    );
    // The fixture must tell total debt apart from long-term debt, or a mapping from the
    // wrong Yahoo field would pass.
    assert_ne!(
        expected,
        fixture_series_newest_first(&body, prefix, "LongTermDebt")
    );

    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param_includes("type", format!("{prefix}TotalDebt"))
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(&body);
    });

    let response = FundamentalsBuilder::new(&timeseries_client(&server), sym)
        .balance_sheet_with_diagnostics(quarterly, None)
        .await
        .unwrap();

    mock.assert();
    assert!(
        response.diagnostics.is_empty(),
        "{:?}",
        response.diagnostics
    );
    let rows: Vec<BalanceSheetRow> = response.data;
    let actual: Vec<(ReportingPeriod, Money)> = rows
        .iter()
        .filter_map(|r| Some((r.period.clone(), r.total_debt.clone()?)))
        .collect();
    assert_eq!(actual, expected);
}

#[tokio::test]
async fn offline_balance_sheet_annual_maps_total_debt() {
    assert_offline_balance_sheet_maps_total_debt("GOOG", false).await;
}

#[tokio::test]
async fn offline_balance_sheet_quarterly_maps_total_debt() {
    assert_offline_balance_sheet_maps_total_debt("GOOG", true).await;
}

/* ---------------- trailing twelve months ---------------- */

/// Answers `sym`'s trailing timeseries request only if it asks for every `trailing{field}`.
fn mock_trailing_timeseries<'a>(
    server: &'a MockServer,
    sym: &str,
    fields: &[&str],
    body: &str,
) -> httpmock::Mock<'a> {
    server.mock(|when, then| {
        let when = fields.iter().fold(
            when.method(GET).path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            )),
            |when, field| when.query_param_includes("type", format!("trailing{field}")),
        );
        when.query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    })
}

/// The newest `trailing{field}` point in a fixture. The fixtures hold more than one
/// trailing period, so a row from an older period would not match.
fn latest_trailing_point(body: &str, field: &str) -> (ReportingPeriod, Money) {
    let points = fixture_series_newest_first(body, "trailing", field);
    assert!(
        points.len() > 1,
        "fixture should hold several trailing{field} periods; record with YF_RECORD=1 first"
    );
    points.into_iter().next().unwrap()
}

async fn assert_offline_ttm_income_is_latest_trailing_row(sym: &str) {
    let body = fixture("timeseries_income_statement_trailing", sym);
    let (period, net_income) = latest_trailing_point(&body, "NetIncomeFromContinuingOperations");

    let server = MockServer::start();
    let mock =
        mock_trailing_timeseries(&server, sym, &["NetIncomeFromContinuingOperations"], &body);

    let row = Ticker::new(&timeseries_client(&server), sym)
        .ttm_income_stmt()
        .await
        .unwrap()
        .expect("trailing row");

    mock.assert();
    assert_eq!(row.period, period);
    assert_eq!(row.net_income_from_continuing_operations, Some(net_income));
}

#[tokio::test]
async fn offline_ttm_income_is_latest_trailing_row() {
    assert_offline_ttm_income_is_latest_trailing_row("GOOG").await;
}

#[tokio::test]
async fn offline_ttm_income_covers_a_quarter_missing_from_quarterly_data() {
    // AMZN's quarterly data has no 2026-06-30 quarter; Yahoo's trailing row still exists.
    assert_offline_ttm_income_is_latest_trailing_row("AMZN").await;
}

#[tokio::test]
async fn offline_ttm_cashflow_is_latest_trailing_row() {
    let sym = "GOOG";
    let body = fixture("timeseries_cash_flow_trailing", sym);
    let (period, net_income) = latest_trailing_point(&body, "NetIncome");

    let server = MockServer::start();
    let mock = mock_trailing_timeseries(&server, sym, &["NetIncome"], &body);

    let row = Ticker::new(&timeseries_client(&server), sym)
        .ttm_cashflow()
        .await
        .unwrap()
        .expect("trailing row");

    mock.assert();
    assert_eq!(row.period, period);
    assert_eq!(row.net_income, Some(net_income));
}

#[tokio::test]
async fn offline_ttm_income_maps_cost_of_revenue_and_ebit() {
    let sym = "GOOG";
    let body = fixture("timeseries_income_statement_trailing", sym);
    let (period, cost_of_revenue) = latest_trailing_point(&body, "CostOfRevenue");
    let (ebit_period, ebit) = latest_trailing_point(&body, "EBIT");
    assert_eq!(ebit_period, period);

    let server = MockServer::start();
    let mock = mock_trailing_timeseries(&server, sym, &["CostOfRevenue", "EBIT"], &body);

    let row = Ticker::new(&timeseries_client(&server), sym)
        .ttm_income_stmt()
        .await
        .unwrap()
        .expect("trailing row");

    mock.assert();
    assert_eq!(row.period, period);
    assert_eq!(row.cost_of_revenue, Some(cost_of_revenue));
    assert_eq!(row.ebit, Some(ebit));
}

#[tokio::test]
async fn offline_ttm_statements_are_none_without_trailing_data() {
    let sym = "NOTTM";
    let body = r#"{"timeseries": {"result": [], "error": null}}"#;
    let server = MockServer::start();
    let mock = mock_trailing_timeseries(&server, sym, &[], body);
    let ticker = Ticker::new(&timeseries_client(&server), sym);

    assert_eq!(ticker.ttm_income_stmt().await.unwrap(), None);
    assert_eq!(ticker.ttm_cashflow().await.unwrap(), None);
    mock.assert_calls(2);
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
