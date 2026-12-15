use httpmock::{Method::GET, Mock, MockServer};
use paft::fundamentals::holders::TransactionType;
use url::Url;
use yfinance_rs::{HoldersBuilder, Ticker, YfClient};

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

fn mock_quote<'a>(server: &'a MockServer, sym: &str, quote_fields: &str) -> Mock<'a> {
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

fn institution_ownership_body(rows: &str) -> String {
    format!(
        r#"{{"quoteSummary":{{"result":[{{"institutionOwnership":{{"ownershipList":[{rows}]}}}}],"error":null}}}}"#
    )
}

#[tokio::test]
async fn missing_institution_ownership_module_gives_no_holders() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "NOOWN",
        "institutionOwnership",
        r#"{"quoteSummary":{"result":[{}],"error":null}}"#,
    );

    let rows = HoldersBuilder::new(&client(&server), "NOOWN")
        .institutional_holders()
        .await
        .unwrap();

    mock.assert();
    assert!(rows.is_empty());
}

#[tokio::test]
async fn missing_ownership_list_gives_no_holders() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "NOLIST",
        "institutionOwnership",
        r#"{"quoteSummary":{"result":[{"institutionOwnership":{}}],"error":null}}"#,
    );

    let rows = HoldersBuilder::new(&client(&server), "NOLIST")
        .institutional_holders()
        .await
        .unwrap();

    mock.assert();
    assert!(rows.is_empty());
}

#[tokio::test]
async fn malformed_optional_holder_raw_field_is_omitted_without_dropping_row() {
    let server = MockServer::start();
    let body = institution_ownership_body(
        r#"{"organization":"Malformed Capital","position":{"raw":"not-a-number"},"reportDate":{"raw":1704067200}},
           {"organization":"Valid Capital","position":{"raw":10},"reportDate":{"raw":1704067200}}"#,
    );
    let mock = mock_module(&server, "BADHOLDER", "institutionOwnership", &body);

    let rows = HoldersBuilder::new(&client(&server), "BADHOLDER")
        .institutional_holders()
        .await
        .unwrap();

    mock.assert();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].holder, "Malformed Capital");
    assert!(rows[0].shares.is_none());
    assert_eq!(rows[1].holder, "Valid Capital");
    assert_eq!(rows[1].shares, Some(10));
}

#[tokio::test]
async fn insider_roster_missing_position_is_not_defaulted_to_officer() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "AAPL",
        "insiderHolders",
        r#"{"quoteSummary":{"result":[{"insiderHolders":{"holders":[{
            "name":"MISSING POSITION","transactionDescription":"Sale",
            "latestTransDate":{"raw":1704067200},"positionDirectDate":{"raw":1704067200}
        }]}}],"error":null}}"#,
    );

    let rows = Ticker::new(&client(&server), "AAPL")
        .insider_roster_holders()
        .await
        .unwrap();

    mock.assert();
    assert!(rows.is_empty());
}

#[tokio::test]
async fn holder_value_is_omitted_when_currency_cannot_be_resolved() {
    let server = MockServer::start();
    let body = institution_ownership_body(
        r#"{"organization":"No Currency Capital","position":{"raw":10},
            "reportDate":{"raw":1704067200},"value":{"raw":12345}}"#,
    );
    let mock = mock_module(&server, "NOCURRENCY", "institutionOwnership", &body);

    let rows = Ticker::new(&client(&server), "NOCURRENCY")
        .institutional_holders()
        .await
        .unwrap();

    mock.assert();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].holder, "No Currency Capital");
    assert_eq!(rows[0].shares, Some(10));
    assert!(rows[0].value.is_none());
}

#[tokio::test]
async fn holder_value_is_omitted_when_quote_currency_is_invalid() {
    let server = MockServer::start();
    let body = institution_ownership_body(
        r#"{"organization":"Invalid Currency Capital","position":{"raw":10},
            "reportDate":{"raw":1704067200},"value":{"raw":12345}}"#,
    );
    let holders_mock = mock_module(&server, "BADENRICH", "institutionOwnership", &body);
    let quote_mock = mock_quote(&server, "BADENRICH", r#""currency":"!!!""#);

    let rows = HoldersBuilder::new(&client(&server), "BADENRICH")
        .institutional_holders()
        .await
        .unwrap();

    holders_mock.assert();
    quote_mock.assert();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].shares, Some(10));
    assert!(rows[0].value.is_none());
}

#[tokio::test]
async fn insider_transaction_value_uses_trading_currency_when_financial_currency_differs() {
    let server = MockServer::start();
    let holders_mock = mock_module(
        &server,
        "SAP",
        "insiderTransactions",
        r#"{"quoteSummary":{"result":[{"insiderTransactions":{"transactions":[{
            "filerName":"EXAMPLE INSIDER","filerRelation":"Officer","transactionText":"Sale",
            "shares":{"raw":10},"value":{"raw":1234},"startDate":{"raw":1704067200},"filerUrl":""
        }]}}],"error":null}}"#,
    );
    let quote_mock = mock_quote(
        &server,
        "SAP",
        r#""currency":"USD","financialCurrency":"EUR""#,
    );

    let rows = Ticker::new(&client(&server), "SAP")
        .insider_transactions()
        .await
        .unwrap();

    holders_mock.assert();
    quote_mock.assert();
    assert_eq!(rows.len(), 1);
    let value = rows[0].value.as_ref().expect("value should map");
    assert_eq!(value.currency().to_string(), "USD");
    assert_eq!(value.amount(), paft::Decimal::from(1234u64));
    assert!(rows[0].url.is_none());
}

#[tokio::test]
async fn blank_no_cash_insider_transaction_is_inferred_as_exercise() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "AAPL",
        "insiderTransactions",
        r#"{"quoteSummary":{"result":[{"insiderTransactions":{"transactions":[{
            "filerName":"COOK TIMOTHY D","filerRelation":"Officer","transactionText":"",
            "shares":{"raw":131576},"value":null,"startDate":{"raw":1775001600},"filerUrl":""
        }]}}],"error":null}}"#,
    );

    let rows = HoldersBuilder::new(&client(&server), "AAPL")
        .insider_transactions()
        .await
        .unwrap();

    mock.assert();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].transaction_type, TransactionType::Exercise);
    assert_eq!(rows[0].shares, Some(131_576));
    assert!(rows[0].value.is_none());
    assert!(rows[0].url.is_none());
}

#[tokio::test]
async fn major_holder_with_unconvertible_percent_is_omitted() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "MAJOR",
        "majorHoldersBreakdown",
        r#"{"quoteSummary":{"result":[{"majorHoldersBreakdown":{
            "insidersPercentHeld":{"raw":1e30},"institutionsPercentHeld":{"raw":0.25},
            "institutionsCount":{"raw":42}
        }}],"error":null}}"#,
    );

    let rows = HoldersBuilder::new(&client(&server), "MAJOR")
        .major_holders()
        .await
        .unwrap();

    mock.assert();
    assert_eq!(rows.len(), 1);
    assert!(
        rows[0]
            .category
            .contains("% of Shares Held by Institutions")
    );
}

#[tokio::test]
async fn net_share_purchase_activity_without_period_is_dropped() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "NETBAD",
        "netSharePurchaseActivity",
        r#"{"quoteSummary":{"result":[{"netSharePurchaseActivity":{
            "period":"","buyInfoShares":{"raw":10}
        }}],"error":null}}"#,
    );

    let activity = HoldersBuilder::new(&client(&server), "NETBAD")
        .net_share_purchase_activity()
        .await
        .unwrap();

    mock.assert();
    assert!(activity.is_none());
}

#[tokio::test]
async fn net_share_purchase_activity_omits_unconvertible_percent_and_keeps_the_rest() {
    let server = MockServer::start();
    let mock = mock_module(
        &server,
        "NETPCT",
        "netSharePurchaseActivity",
        r#"{"quoteSummary":{"result":[{"netSharePurchaseActivity":{
            "period":"6m","buyInfoShares":{"raw":10},"netPercentInsiderShares":{"raw":1e30}
        }}],"error":null}}"#,
    );

    let activity = HoldersBuilder::new(&client(&server), "NETPCT")
        .net_share_purchase_activity()
        .await
        .unwrap()
        .expect("valid period should keep the activity");

    mock.assert();
    assert_eq!(activity.buy_shares, Some(10));
    assert!(activity.net_percent_insider_shares.is_none());
}
