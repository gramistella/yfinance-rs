use httpmock::Method::GET;
use httpmock::MockServer;
use paft::money::{Currency, IsoCurrency, Money};
use url::Url;
use yfinance_rs::core::conversions::money_from_f64;
use yfinance_rs::{FundamentalsBuilder, OptionLineItemExt, StatementPeriod, Ticker, YfClient};

fn gbp(value: f64) -> Money {
    money_from_f64(value, Currency::Iso(IsoCurrency::GBP)).expect("known-good GBP literal")
}

#[tokio::test]
async fn statements_use_first_valid_currency_code_and_compare_units() {
    let server = MockServer::start();
    let sym = "MIXEDUNITS";
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": { "type": ["EQT07_12M"] },
          "timestamp": [1704067200, 1735689600, 1767225600],
          "EQT07_12M": [
            {
              "asOfDate": "2024-01-01",
              "currencyCode": "!!!",
              "restatedValue": {"raw": 41.0}
            },
            {
              "asOfDate": "2025-01-01",
              "currencyCode": "GBp",
              "restatedValue": {"raw": 42.0}
            },
            {
              "asOfDate": "2026-01-01",
              "currencyCode": "GBX",
              "restatedValue": {"raw": 43.0}
            }
          ]
        }],
        "error": null
      }
    }"#;

    let timeseries_mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param_exists("type")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    });
    let quote_mock = server.mock(|when, then| {
        when.method(GET)
            .path("/v7/finance/quote")
            .query_param("symbols", sym);
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{"quoteResponse":{"result":[{"symbol":"MIXEDUNITS","financialCurrency":"USD"}],"error":null}}"#,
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
        .base_quote_v7(Url::parse(&format!("{}/v7/finance/quote", server.base_url())).unwrap())
        ._preauth("cookie", "crumb")
        .build()
        .unwrap();

    let rows = FundamentalsBuilder::new(&client, sym)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .expect("best-effort invalid direct value should not poison later valid values")
        .income_statement;

    timeseries_mock.assert();
    assert_eq!(
        quote_mock.calls(),
        0,
        "valid same-payload currencyCode should avoid quote enrichment"
    );
    assert_eq!(rows.len(), 3);

    let invalid = rows
        .iter()
        .find(|row| row.period.to_string() == "2024-01-01")
        .unwrap();
    let first_valid = rows
        .iter()
        .find(|row| row.period.to_string() == "2025-01-01")
        .unwrap();
    let equivalent = rows
        .iter()
        .find(|row| row.period.to_string() == "2026-01-01")
        .unwrap();

    assert!(invalid.total_revenue.is_none());
    assert_eq!(first_valid.total_revenue, Some(gbp(42.0).into()));
    assert_eq!(equivalent.total_revenue, Some(gbp(43.0).into()));
}

#[tokio::test]
async fn statements_use_timeseries_currency_code_before_enrichment() {
    let server = MockServer::start();
    let sym = "DIRECT";
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": { "type": ["EQT07_12M"] },
          "timestamp": [1704067200],
          "EQT07_12M": [{
            "asOfDate": "2024-01-01",
            "periodType": "12M",
            "currencyCode": "EUR",
            "restatedValue": {"raw": 42.0}
          }]
        }],
        "error": null
      }
    }"#;

    let timeseries_mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param_exists("type")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    });
    let quote_mock = server.mock(|when, then| {
        when.method(GET)
            .path("/v7/finance/quote")
            .query_param("symbols", sym);
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{"quoteResponse":{"result":[{"symbol":"DIRECT","financialCurrency":"USD"}],"error":null}}"#,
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
        .base_quote_v7(Url::parse(&format!("{}/v7/finance/quote", server.base_url())).unwrap())
        ._preauth("cookie", "crumb")
        .build()
        .unwrap();

    let rows = Ticker::new(&client, sym)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap()
        .income_statement;

    timeseries_mock.assert();
    assert_eq!(quote_mock.calls(), 0);
    assert_eq!(
        rows.first()
            .and_then(|row| row.total_revenue.value())
            .map(|money| money.currency().clone()),
        Some(Currency::Iso(IsoCurrency::EUR))
    );
}

#[tokio::test]
async fn values_in_different_currency_codes_each_keep_their_own_currency() {
    let server = MockServer::start();
    let sym = "MIXEDCURRENCY";
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": { "type": ["EQT07_12M"] },
          "timestamp": [1704067200, 1735689600],
          "EQT07_12M": [
            {
              "asOfDate": "2024-01-01",
              "periodType": "12M",
              "currencyCode": "USD",
              "restatedValue": {"raw": 42.0}
            },
            {
              "asOfDate": "2025-01-01",
              "periodType": "12M",
              "currencyCode": "EUR",
              "restatedValue": {"raw": 43.0}
            }
          ]
        }],
        "error": null
      }
    }"#;

    let mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param_exists("type")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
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
        .build()
        .unwrap();

    let rows = FundamentalsBuilder::new(&client, sym)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .expect("a currency change should not abort the statement")
        .income_statement;

    assert_eq!(rows.len(), 2);
    let earlier = rows
        .iter()
        .find(|row| row.period.to_string() == "2024-01-01")
        .unwrap();
    let later = rows
        .iter()
        .find(|row| row.period.to_string() == "2025-01-01")
        .unwrap();
    assert_eq!(
        earlier.total_revenue,
        Some(
            money_from_f64(42.0, Currency::Iso(IsoCurrency::USD))
                .expect("known-good USD literal")
                .into()
        )
    );
    assert_eq!(
        later.total_revenue,
        Some(
            money_from_f64(43.0, Currency::Iso(IsoCurrency::EUR))
                .expect("known-good EUR literal")
                .into()
        )
    );

    mock.assert();
}

#[tokio::test]
async fn invalid_timeseries_currency_code_omits_the_value() {
    let server = MockServer::start();
    let sym = "BADCURRENCY";
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": { "type": ["EQT07_12M"] },
          "timestamp": [1704067200],
          "EQT07_12M": [{
            "asOfDate": "2024-01-01",
            "periodType": "12M",
            "currencyCode": "!!!",
            "restatedValue": {"raw": 42.0}
          }]
        }],
        "error": null
      }
    }"#;

    let timeseries_mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param_exists("type")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    });
    let quote_mock = server.mock(|when, then| {
        when.method(GET)
            .path("/v7/finance/quote")
            .query_param("symbols", sym);
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{"quoteResponse":{"result":[{"symbol":"BADCURRENCY","financialCurrency":"USD"}],"error":null}}"#,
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
        .base_quote_v7(Url::parse(&format!("{}/v7/finance/quote", server.base_url())).unwrap())
        ._preauth("cookie", "crumb")
        .build()
        .unwrap();

    let rows = FundamentalsBuilder::new(&client, sym)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .expect("best-effort invalid direct timeseries currency should not fail")
        .income_statement;

    timeseries_mock.assert();
    assert_eq!(quote_mock.calls(), 0);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].total_revenue.is_none());
}

#[tokio::test]
async fn statements_omit_values_when_enriched_currency_is_invalid() {
    let server = MockServer::start();
    let sym = "BADENRICH";
    let body = r#"{
      "timeseries": {
        "result": [{
          "meta": { "type": ["EQT07_12M"] },
          "timestamp": [1704067200],
          "EQT07_12M": [{
            "asOfDate": "2024-01-01",
            "periodType": "12M",
            "restatedValue": {"raw": 42.0}
          }]
        }],
        "error": null
      }
    }"#;

    let timeseries_mock = server.mock(|when, then| {
        when.method(GET)
            .path(format!(
                "/ws/fundamentals-timeseries/v1/finance/timeseries/{sym}"
            ))
            .query_param_exists("type")
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    });
    let quote_mock = server.mock(|when, then| {
        when.method(GET)
            .path("/v7/finance/quote")
            .query_param("symbols", sym);
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{"quoteResponse":{"result":[{"symbol":"BADENRICH","quoteType":"EQUITY","financialCurrency":"!!!"}],"error":null}}"#,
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
        .base_quote_v7(Url::parse(&format!("{}/v7/finance/quote", server.base_url())).unwrap())
        // After the bad quote currency the resolver tries quoteSummary and
        // profile. They get a 404 from the mock server instead of reaching Yahoo.
        .base_quote_api(
            Url::parse(&format!("{}/v10/finance/quoteSummary/", server.base_url())).unwrap(),
        )
        ._preauth("cookie", "crumb")
        .build()
        .unwrap();

    let rows = FundamentalsBuilder::new(&client, sym)
        .financial_statements(StatementPeriod::Annual, None)
        .await
        .unwrap()
        .income_statement;

    timeseries_mock.assert();
    quote_mock.assert();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].total_revenue.is_none());
}
