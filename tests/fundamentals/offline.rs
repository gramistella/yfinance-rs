use httpmock::Method::GET;
use httpmock::MockServer;
use paft::domain::ReportingPeriod;
use paft::money::{Currency, IsoCurrency, Money};
use url::Url;
use yfinance_rs::core::conversions::{i64_to_date, money_from_f64};
use yfinance_rs::{Ticker, YfClient};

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

/* ---------------- trailing twelve months ---------------- */

/// `(period, value)` points of `trailing{field}` in a fixture, newest first.
fn trailing_points_newest_first(body: &str, field: &str) -> Vec<(ReportingPeriod, Money)> {
    let key = format!("trailing{field}");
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
            let money =
                money_from_f64(value, Currency::Iso(IsoCurrency::USD)).expect("fixture value");
            (period, money)
        })
        .collect()
}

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

#[tokio::test]
async fn offline_ttm_income_covers_a_quarter_missing_from_quarterly_data() {
    // AMZN's quarterly data has no 2026-06-30 quarter; Yahoo's trailing row still exists.
    let sym = "AMZN";
    let body = fixture("timeseries_income_statement_trailing", sym);
    let field = "NetIncomeFromContinuingOperations";
    let points = trailing_points_newest_first(&body, field);
    assert!(
        points.len() > 1,
        "fixture should hold several trailing{field} periods; record with YF_RECORD=1 first"
    );
    let (period, net_income) = points.into_iter().next().unwrap();

    let server = MockServer::start();
    let mock = mock_trailing_timeseries(&server, sym, &[field], &body);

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
