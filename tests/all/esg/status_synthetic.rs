use httpmock::{Method::GET, MockServer};
use url::Url;
use yfinance_rs::{EsgBuilder, Ticker, YfClient};

fn preauthed_client(server: &MockServer) -> YfClient {
    YfClient::builder()
        .base_quote_api(
            Url::parse(&format!("{}/v10/finance/quoteSummary/", server.base_url())).unwrap(),
        )
        ._preauth("cookie", "crumb")
        .build()
        .unwrap()
}

const NOT_FOUND_BODY: &str = r#"{
  "quoteSummary": {
    "error": {
      "code": "Not Found",
      "description": "No fundamentals data found for symbol: MSFT"
    },
    "result": null
  }
}"#;

#[tokio::test]
async fn esg_http_not_found_returns_error() {
    let sym = "MSFT";
    let server = MockServer::start();

    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!("/v10/finance/quoteSummary/{sym}"))
            .query_param("modules", "esgScores")
            .query_param("crumb", "crumb");
        then.status(404)
            .header("content-type", "application/json")
            .body(NOT_FOUND_BODY);
    });

    let ticker = Ticker::new(&preauthed_client(&server), sym);
    let err = ticker.sustainability().await.unwrap_err();

    mock.assert();
    assert!(err.to_string().contains("Not found"));
}

#[tokio::test]
async fn esg_not_found_body_returns_error() {
    let sym = "MSFT";
    let server = MockServer::start();

    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!("/v10/finance/quoteSummary/{sym}"))
            .query_param("modules", "esgScores")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(NOT_FOUND_BODY);
    });

    let ticker = Ticker::new(&preauthed_client(&server), sym);
    let err = ticker.sustainability().await.unwrap_err();

    mock.assert();
    assert!(err.to_string().contains("No fundamentals data found"));
}

#[tokio::test]
async fn missing_esg_module_gives_no_scores() {
    let sym = "MSFT";
    let server = MockServer::start();

    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!("/v10/finance/quoteSummary/{sym}"))
            .query_param("modules", "esgScores")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{
                  "quoteSummary": {
                    "result": [{}],
                    "error": null
                  }
                }"#,
            );
    });

    let client = preauthed_client(&server);
    let summary = EsgBuilder::new(&client, sym).fetch().await.unwrap();

    mock.assert();
    assert!(summary.scores.is_none());
}

#[tokio::test]
async fn malformed_esg_raw_score_is_omitted_without_json_error() {
    let sym = "BADESG";
    let server = MockServer::start();

    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!("/v10/finance/quoteSummary/{sym}"))
            .query_param("modules", "esgScores")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{
                  "quoteSummary": {
                    "result": [{
                      "esgScores": {
                        "environmentScore": { "raw": "not-a-number" },
                        "socialScore": { "raw": 2.5 },
                        "governanceScore": { "raw": 3.5 }
                      }
                    }],
                    "error": null
                  }
                }"#,
            );
    });

    let client = preauthed_client(&server);
    let summary = EsgBuilder::new(&client, sym).fetch().await.unwrap();

    mock.assert();
    let scores = summary.scores.expect("valid siblings keep ESG scores");
    assert!(scores.environmental.is_none());
    assert!(scores.social.is_some());
    assert!(scores.governance.is_some());
}
