use crate::common::{assert_fields_parse, live_or_record_enabled};
use yfinance_rs::{Ticker, YfClient};

/// Shape check for the holders quoteSummary modules. With `YF_RECORD=1` it
/// records the `holders_api_*` and `quote_v7` fixtures the offline holders
/// tests read.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_holders_smoke_and_or_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let t = Ticker::new(&client, "AAPL");

    let major = t.major_holders_with_diagnostics().await.unwrap();
    assert_fields_parse("majorHoldersBreakdown", &major.diagnostics);
    assert!(!major.data.is_empty(), "major holders");

    let mutual_fund = t.mutual_fund_holders_with_diagnostics().await.unwrap();
    assert_fields_parse("fundOwnership", &mutual_fund.diagnostics);
    assert!(
        mutual_fund.data.first().is_some_and(|h| h.shares.is_some()),
        "mutual fund holders with shares"
    );

    // Yahoo often sends no recent insider transactions, so only the shape is checked.
    let insider_trans = t.insider_transactions_with_diagnostics().await.unwrap();
    assert_fields_parse("insiderTransactions", &insider_trans.diagnostics);

    let insider_roster = t.insider_roster_holders_with_diagnostics().await.unwrap();
    assert_fields_parse("insiderHolders", &insider_roster.diagnostics);
    assert!(!insider_roster.data.is_empty(), "insider roster");

    let net_purchase = t
        .net_share_purchase_activity_with_diagnostics()
        .await
        .unwrap();
    assert_fields_parse("netSharePurchaseActivity", &net_purchase.diagnostics);
    assert!(
        net_purchase
            .data
            .is_some_and(|activity| activity.total_insider_shares.is_some()),
        "net share purchase activity"
    );

    for sym in ["AAPL", "SAP", "TSCO.L"] {
        let institutional = Ticker::new(&client, sym)
            .institutional_holders_with_diagnostics()
            .await
            .unwrap();
        assert_fields_parse("institutionOwnership", &institutional.diagnostics);
        assert!(
            institutional
                .data
                .first()
                .is_some_and(|h| h.shares.is_some() && h.value.is_some()),
            "{sym} institutional holders with shares and value"
        );
    }
}
