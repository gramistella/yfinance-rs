use httpmock::{Method::GET, Mock, MockServer};
use paft::money::{Currency, IsoCurrency};
use url::Url;
use yfinance_rs::{YfClient, analysis::AnalysisBuilder};

const NO_MODULE_BODY: &str = r#"{"quoteSummary":{"result":[{}],"error":null}}"#;

fn client(server: &MockServer) -> YfClient {
    YfClient::builder()
        .base_quote_v7(Url::parse(&format!("{}/v7/finance/quote", server.base_url())).unwrap())
        .base_quote_api(
            Url::parse(&format!("{}/v10/finance/quoteSummary/", server.base_url())).unwrap(),
        )
        ._preauth("cookie", "crumb")
        .build()
        .unwrap()
}

fn mock_module<'a>(server: &'a MockServer, sym: &str, module: &str, body: &str) -> Mock<'a> {
    server.mock(|when, then| {
        when.method(GET)
            .path(format!("/v10/finance/quoteSummary/{sym}"))
            .query_param("modules", module)
            .query_param("crumb", "crumb");
        then.status(200)
            .header("content-type", "application/json")
            .body(body);
    })
}

fn mock_quote_currency<'a>(server: &'a MockServer, sym: &str, quote_fields: &str) -> Mock<'a> {
    server.mock(|when, then| {
        when.method(GET)
            .path("/v7/finance/quote")
            .query_param("symbols", sym);
        then.status(200)
            .header("content-type", "application/json")
            .body(format!(
                r#"{{"quoteResponse":{{"result":[{{"symbol":"{sym}","quoteType":"EQUITY",{quote_fields}}}],"error":null}}}}"#
            ));
    })
}

fn recommendation_trend_body(entry: &str) -> String {
    format!(
        r#"{{"quoteSummary":{{"result":[{{"recommendationTrend":{{"trend":[{{{entry}}}]}}}}],"error":null}}}}"#
    )
}

#[tokio::test]
async fn missing_recommendation_trend_module_gives_no_rows() {
    let server = MockServer::start();
    let mock = mock_module(&server, "NORECS", "recommendationTrend", NO_MODULE_BODY);

    let rows = AnalysisBuilder::new(&client(&server), "NORECS")
        .recommendations()
        .await
        .unwrap();

    mock.assert();
    assert!(rows.is_empty());
}

#[tokio::test]
async fn missing_earnings_trend_module_gives_no_rows() {
    let server = MockServer::start();
    let mock = mock_module(&server, "NOTREND", "earningsTrend", NO_MODULE_BODY);

    let rows = AnalysisBuilder::new(&client(&server), "NOTREND")
        .earnings_trend(None)
        .await
        .unwrap();

    mock.assert();
    assert!(rows.is_empty());
}

#[tokio::test]
async fn missing_financial_data_module_gives_empty_price_target() {
    let server = MockServer::start();
    let mock = mock_module(&server, "NOPRICE", "financialData", NO_MODULE_BODY);

    let target = AnalysisBuilder::new(&client(&server), "NOPRICE")
        .analyst_price_target(None)
        .await
        .unwrap();

    mock.assert();
    assert_eq!(target.mean, None);
    assert_eq!(target.number_of_analysts, None);
}

#[tokio::test]
async fn recommendation_trend_row_without_period_is_dropped() {
    let server = MockServer::start();
    let body =
        recommendation_trend_body(r#""strongBuy":1,"buy":2,"hold":3,"sell":4,"strongSell":5"#);
    let mock = mock_module(&server, "AAPL", "recommendationTrend", &body);

    let rows = AnalysisBuilder::new(&client(&server), "AAPL")
        .recommendations()
        .await
        .unwrap();

    mock.assert();
    assert!(rows.is_empty());
}

#[tokio::test]
async fn recommendation_count_below_zero_is_omitted_and_row_kept() {
    let server = MockServer::start();
    let body = recommendation_trend_body(
        r#""period":"0m","strongBuy":-1,"buy":2,"hold":3,"sell":4,"strongSell":5"#,
    );
    let mock = mock_module(&server, "AAPL", "recommendationTrend", &body);

    let rows = AnalysisBuilder::new(&client(&server), "AAPL")
        .recommendations()
        .await
        .unwrap();

    mock.assert();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].strong_buy, None);
    assert_eq!(rows[0].buy, Some(2));
}

#[tokio::test]
async fn recommendation_count_of_wrong_type_is_omitted_and_row_kept() {
    let server = MockServer::start();
    let body = recommendation_trend_body(
        r#""period":"0m","strongBuy":"one","buy":2,"hold":3,"sell":4,"strongSell":5"#,
    );
    let mock = mock_module(&server, "AAPL", "recommendationTrend", &body);

    let rows = AnalysisBuilder::new(&client(&server), "AAPL")
        .recommendations()
        .await
        .unwrap();

    mock.assert();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].strong_buy, None);
    assert_eq!(rows[0].buy, Some(2));
}

#[tokio::test]
async fn upgrades_downgrades_keep_rows_when_optional_fields_are_invalid() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "AAPL",
        "upgradeDowngradeHistory",
        r#"{"quoteSummary":{"result":[{"upgradeDowngradeHistory":{"history":[
            {"epochGradeDate":1704067200,"firm":"Example Research","fromGrade":"!!!","toGrade":"Buy","action":"!!!"},
            {"epochGradeDate":1704153600,"firm":[],"fromGrade":"Hold","toGrade":"Buy","action":"up"}
        ]}}],"error":null}}"#,
    );

    let rows = AnalysisBuilder::new(&client(&server), "AAPL")
        .upgrades_downgrades()
        .await
        .unwrap();

    mock.assert();
    assert_eq!(rows.len(), 2);
    assert!(rows[0].from_grade.is_none());
    assert_eq!(
        rows[0]
            .to_grade
            .as_ref()
            .map(ToString::to_string)
            .as_deref(),
        Some("BUY")
    );
    assert!(rows[0].action.is_none());
    assert!(rows[1].firm.is_none());
}

#[tokio::test]
async fn price_target_prices_are_omitted_when_currency_cannot_be_resolved() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "NOCURRENCY",
        "financialData",
        r#"{"quoteSummary":{"result":[{"financialData":{
            "targetMeanPrice":{"raw":10.0},"targetHighPrice":{"raw":12.0},
            "targetLowPrice":{"raw":8.0},"numberOfAnalystOpinions":{"raw":7}
        }}],"error":null}}"#,
    );

    let target = AnalysisBuilder::new(&client(&server), "NOCURRENCY")
        .analyst_price_target(None)
        .await
        .unwrap();

    mock.assert();
    assert!(target.mean.is_none());
    assert_eq!(target.number_of_analysts, Some(7));
}

#[tokio::test]
async fn price_target_takes_its_currency_from_the_quote() {
    let server = MockServer::start();
    let target_mock = mock_module(
        &server,
        "PRICEFX",
        "financialData",
        r#"{"quoteSummary":{"result":[{"financialData":{
            "targetMeanPrice":{"raw":10.0},"targetHighPrice":{"raw":12.0},"targetLowPrice":{"raw":8.0}
        }}],"error":null}}"#,
    );
    let quote_mock = mock_quote_currency(&server, "PRICEFX", r#""currency":"USD""#);

    let target = AnalysisBuilder::new(&client(&server), "PRICEFX")
        .analyst_price_target(None)
        .await
        .unwrap();

    target_mock.assert();
    quote_mock.assert();
    assert_eq!(
        target.mean.as_ref().map(|price| price.currency().clone()),
        Some(Currency::Iso(IsoCurrency::USD))
    );
}

#[tokio::test]
async fn earnings_trend_omits_values_when_quote_currency_is_invalid() {
    let server = MockServer::start();
    let trend_mock = mock_module(
        &server,
        "BADENRICH",
        "earningsTrend",
        r#"{"quoteSummary":{"result":[{"earningsTrend":{"trend":[{
            "period":"0q",
            "revenueEstimate":{"avg":{"raw":1000},"numberOfAnalysts":{"raw":3}}
        }]}}],"error":null}}"#,
    );
    let quote_mock = mock_quote_currency(&server, "BADENRICH", r#""financialCurrency":"!!!""#);

    let rows = AnalysisBuilder::new(&client(&server), "BADENRICH")
        .earnings_trend(None)
        .await
        .unwrap();

    trend_mock.assert();
    quote_mock.assert();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].revenue_estimate.avg.is_none());
}

#[tokio::test]
async fn price_target_uses_the_override_currency_without_a_quote_request() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "OVERRIDE",
        "financialData",
        r#"{"quoteSummary":{"result":[{"financialData":{"targetMeanPrice":{"raw":10.0}}}],"error":null}}"#,
    );

    let target = AnalysisBuilder::new(&client(&server), "OVERRIDE")
        .analyst_price_target(Some(Currency::Iso(IsoCurrency::USD)))
        .await
        .unwrap();

    mock.assert();
    assert_eq!(
        target.mean.as_ref().map(|price| price.currency().clone()),
        Some(Currency::Iso(IsoCurrency::USD))
    );
}

#[tokio::test]
async fn fractional_analyst_count_is_rounded() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "MSFT",
        "financialData",
        r#"{"quoteSummary":{"result":[{"financialData":{"numberOfAnalystOpinions":{"raw":12.7}}}],"error":null}}"#,
    );

    let target = AnalysisBuilder::new(&client(&server), "MSFT")
        .analyst_price_target(None)
        .await
        .unwrap();

    mock.assert();
    assert_eq!(target.number_of_analysts, Some(13));
}
