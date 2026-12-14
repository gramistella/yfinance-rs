use crate::common::live_or_record_enabled;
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

    let major = t.major_holders().await.unwrap();
    assert!(!major.is_empty(), "major holders");

    let mutual_fund = t.mutual_fund_holders().await.unwrap();
    assert!(
        mutual_fund.first().is_some_and(|h| h.shares.is_some()),
        "mutual fund holders with shares"
    );

    // Yahoo often sends no recent insider transactions, so only the parse is checked.
    t.insider_transactions().await.unwrap();

    let insider_roster = t.insider_roster_holders().await.unwrap();
    assert!(!insider_roster.is_empty(), "insider roster");

    let net_purchase = t.net_share_purchase_activity().await.unwrap();
    assert!(
        net_purchase.is_some_and(|activity| activity.total_insider_shares.is_some()),
        "net share purchase activity"
    );

    for sym in ["AAPL", "SAP", "TSCO.L"] {
        let institutional = Ticker::new(&client, sym)
            .institutional_holders()
            .await
            .unwrap();
        assert!(
            institutional
                .first()
                .is_some_and(|h| h.shares.is_some() && h.value.is_some()),
            "{sym} institutional holders with shares and value"
        );
    }
}
