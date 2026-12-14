use crate::common::{assert_fields_parse, live_or_record_enabled};
use paft::fundamentals::profile::Profile;
use yfinance_rs::{Ticker, YfClient};

/// Shape check for the profile quoteSummary modules (`assetProfile`,
/// `quoteType`, `fundProfile`). With `YF_RECORD=1` it records the company and
/// fund profile fixtures the offline profile, currency and info tests read.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_profile_smoke_and_or_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();

    for sym in ["AAPL", "MSFT", "TSCO.L"] {
        let profile = Ticker::new(&client, sym)
            .profile_with_diagnostics()
            .await
            .unwrap();
        assert_fields_parse("company profile", &profile.diagnostics);
        let Profile::Company(company) = profile.data else {
            panic!("{sym} should be a company profile");
        };
        assert!(!company.name.is_empty());
        assert!(company.sector.is_some(), "{sym} assetProfile.sector");
        assert!(company.industry.is_some(), "{sym} assetProfile.industry");
        assert!(company.address.is_some(), "{sym} assetProfile address");
    }

    for sym in ["QQQ", "VTSAX"] {
        let profile = Ticker::new(&client, sym)
            .profile_with_diagnostics()
            .await
            .unwrap();
        assert_fields_parse("fund profile", &profile.diagnostics);
        let Profile::Fund(fund) = profile.data else {
            panic!("{sym} should be a fund profile");
        };
        assert!(!fund.name.is_empty());
        assert!(fund.family.is_some(), "{sym} fundProfile.family");
    }
}
