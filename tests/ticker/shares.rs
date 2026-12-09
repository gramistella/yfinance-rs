use chrono::{TimeZone, Utc};
use httpmock::{Method::GET, MockServer};
use url::Url;
use yfinance_rs::{Ticker, YfClient, YfError};

fn fixture(endpoint: &str, symbol: &str) -> String {
    crate::common::fixture(endpoint, symbol, "json")
}

#[tokio::test]
async fn offline_shares_read_restated_values_by_as_of_date() {
    let sym = "NOMETA";
    let server = MockServer::start();

    // No meta, values newest first, and a restated value next to the reported one.
    let mock_annual = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param("symbol", sym)
            .query_param("type", "EQIZJ_12M")
            .query_param_exists("period1")
            .query_param_exists("period2");
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{
                  "timeseries": {
                    "result": [{
                      "timestamp": [1704067200, 1735689600],
                      "EQIZJ_12M": [
                        { "asOfDate": "2024-12-31", "reportedValue": { "raw": 200 } },
                        {
                          "asOfDate": "2023-12-31",
                          "reportedValue": { "raw": 90 },
                          "restatedValue": { "raw": 100 }
                        }
                      ]
                    }],
                    "error": null
                  }
                }"#,
            );
    });

    let client = YfClient::builder()
        .base_timeseries(
            Url::parse(&format!(
                "{}/ws/fundamentals-timeseries/v1/finance/timeseries/",
                server.base_url()
            ))
            .unwrap(),
        )
        .build()
        .unwrap();

    let t = Ticker::new(&client, sym);
    let annual = t.shares().await.unwrap();

    mock_annual.assert();
    let counts: Vec<_> = annual
        .iter()
        .map(|count| (count.date.to_string(), count.shares))
        .collect();
    assert_eq!(
        counts,
        [
            ("2023-12-31".to_owned(), 100),
            ("2024-12-31".to_owned(), 200)
        ]
    );
}

#[tokio::test]
async fn offline_shares_uses_recorded_fixture() {
    let sym = "MSFT";
    let server = MockServer::start();

    let mock_annual = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param("symbol", sym)
            .query_param("type", "EQIZJ_12M")
            .query_param_exists("period1")
            .query_param_exists("period2");
        then.status(200)
            .header("content-type", "application/json")
            .body(fixture("timeseries_shares_annual", sym));
    });

    let mock_quarterly = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param("symbol", sym)
            .query_param("type", "EQIZJ_3M")
            .query_param_exists("period1")
            .query_param_exists("period2");
        then.status(200)
            .header("content-type", "application/json")
            .body(fixture("timeseries_shares_quarterly", sym));
    });

    let client = YfClient::builder()
        .base_timeseries(
            Url::parse(&format!(
                "{}/ws/fundamentals-timeseries/v1/finance/timeseries/",
                server.base_url()
            ))
            .unwrap(),
        )
        .build()
        .unwrap();

    let t = Ticker::new(&client, sym);

    let annual = t.shares().await.unwrap();
    mock_annual.assert();
    assert!(!annual.is_empty(), "annual shares missing from fixture");
    assert!(annual[0].shares > 0, "shares count should be positive");

    let quarterly = t.quarterly_shares().await.unwrap();
    mock_quarterly.assert();
    assert!(
        !quarterly.is_empty(),
        "quarterly shares missing from fixture"
    );
    assert!(quarterly[0].shares > 0, "shares count should be positive");
}

#[tokio::test]
async fn offline_shares_between_uses_explicit_window() {
    let sym = "MSFT";
    let start = Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap();
    let end = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
    let start_ts = start.timestamp().to_string();
    let end_ts = end.timestamp().to_string();
    let server = MockServer::start();

    let mock_annual = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param("symbol", sym)
            .query_param("type", "EQIZJ_12M")
            .query_param("period1", start_ts.as_str())
            .query_param("period2", end_ts.as_str());
        then.status(200)
            .header("content-type", "application/json")
            .body(fixture("timeseries_shares_annual", sym));
    });

    let client = YfClient::builder()
        .base_timeseries(
            Url::parse(&format!(
                "{}/ws/fundamentals-timeseries/v1/finance/timeseries/",
                server.base_url()
            ))
            .unwrap(),
        )
        .build()
        .unwrap();

    let t = Ticker::new(&client, sym);

    let annual = t.shares_between(start, end).await.unwrap();
    mock_annual.assert();
    assert!(!annual.is_empty(), "annual shares missing from fixture");
}

#[tokio::test]
async fn offline_shares_between_rejects_inverted_window() {
    let sym = "MSFT";
    let start = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
    let end = Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap();
    let client = YfClient::default();
    let t = Ticker::new(&client, sym);

    let err = t.shares_between(start, end).await.unwrap_err();

    assert!(matches!(err, YfError::InvalidDates));
}
