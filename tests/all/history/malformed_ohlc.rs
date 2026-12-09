use httpmock::Method::GET;
use httpmock::{Mock, MockServer};
use url::Url;
use yfinance_rs::core::conversions::money_to_f64;
use yfinance_rs::{HistoryBuilder, ProjectionIssue, YfClient, YfError, YfWarning};

/// Two AAPL daily rows: a valid one and one with null OHLC.
const NULL_OHLC_ROW_BODY: &str = r#"{
  "chart":{"result":[{"meta":{"currency":"USD"},"timestamp":[1,2],
    "indicators":{"quote":[{
      "open":[100.0,null],
      "high":[101.0,null],
      "low":[ 99.0,null],
      "close":[100.5,null],
      "volume":[1000,2000]
    }]}}],"error":null}
}"#;

fn mock_aapl_chart<'a>(server: &'a MockServer, body: &'static str) -> Mock<'a> {
    server.mock(|when, then| {
        when.method(GET).path("/v8/finance/chart/AAPL");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    })
}

fn chart_client(server: &MockServer) -> YfClient {
    YfClient::builder()
        .base_chart(Url::parse(&format!("{}/v8/finance/chart/", server.base_url())).unwrap())
        .build()
        .unwrap()
}

#[tokio::test]
async fn history_drops_malformed_ohlc_rows() {
    let server = MockServer::start();
    let mock = mock_aapl_chart(&server, NULL_OHLC_ROW_BODY);
    let client = chart_client(&server);

    let bars = HistoryBuilder::new(&client, "AAPL").fetch().await.unwrap();

    mock.assert();

    assert_eq!(bars.len(), 1, "null OHLC row is dropped");
    assert!((money_to_f64(&bars[0].ohlc.open) - 100.0).abs() < 1e-9);
    assert!((money_to_f64(&bars[0].ohlc.close) - 100.5).abs() < 1e-9);
    assert_eq!(
        bars[0].volume.as_ref().map(ToString::to_string),
        Some("1000".into())
    );
}

#[tokio::test]
async fn history_reports_dropped_malformed_ohlc_rows() {
    let server = MockServer::start();
    let mock = mock_aapl_chart(&server, NULL_OHLC_ROW_BODY);
    let client = chart_client(&server);

    let response = HistoryBuilder::new(&client, "AAPL")
        .fetch_with_diagnostics()
        .await
        .unwrap();

    mock.assert();
    assert!(!response.is_lossless());
    assert!(response.diagnostics.warnings.iter().any(|warning| matches!(
        warning,
        YfWarning::DroppedItem {
            item: "candle",
            reason: ProjectionIssue::MissingRequiredFields { fields },
            ..
        } if fields.as_slice() == ["open", "high", "low", "close"].as_slice()
    )));
}

#[tokio::test]
async fn strict_history_errors_on_dropped_malformed_ohlc_rows() {
    let server = MockServer::start();
    let mock = mock_aapl_chart(&server, NULL_OHLC_ROW_BODY);
    let client = chart_client(&server);

    let err = HistoryBuilder::new(&client, "AAPL")
        .strict()
        .fetch()
        .await
        .unwrap_err();

    mock.assert();
    assert!(matches!(err, YfError::DataQuality(_)));
}

#[tokio::test]
async fn history_drops_unrepresentable_raw_ohlc_before_adjustment() {
    let server = MockServer::start();
    let mock = mock_aapl_chart(
        &server,
        r#"{
          "chart":{"result":[{"meta":{"currency":"USD"},"timestamp":[1,2],
            "indicators":{
              "quote":[{
                "open":[100.0,1e30],
                "high":[101.0,1e30],
                "low":[ 99.0,1e30],
                "close":[100.5,1e30],
                "volume":[1000,2000]
              }],
              "adjclose":[{"adjclose":[100.5,100.0]}]
            }}],"error":null}
        }"#,
    );
    let client = chart_client(&server);

    let bars = HistoryBuilder::new(&client, "AAPL").fetch().await.unwrap();

    mock.assert();

    assert_eq!(
        bars.len(),
        1,
        "raw malformed OHLC row is dropped even if adjusted values would fit"
    );
    assert_eq!(
        bars[0].volume.as_ref().map(ToString::to_string),
        Some("1000".into())
    );
}
