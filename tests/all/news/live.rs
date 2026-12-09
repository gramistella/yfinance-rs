use crate::common::{assert_fields_parse, live_or_record_enabled};
use yfinance_rs::{NewsTab, Ticker, YfClient};

/// Shape check for the news endpoint. With `YF_RECORD=1` it records the
/// latest-news and press-release fixtures the offline news tests read.
#[tokio::test]
#[ignore = "exercise live Yahoo Finance API"]
async fn live_news_smoke_and_or_record() {
    if !live_or_record_enabled() {
        return;
    }

    let client = YfClient::builder().build().unwrap();
    let ticker = Ticker::new(&client, "AAPL");

    for tab in [NewsTab::News, NewsTab::PressReleases] {
        let news = ticker
            .news_builder()
            .tab(tab)
            .fetch_with_diagnostics()
            .await
            .unwrap();
        assert_fields_parse("news", &news.diagnostics);
        let article = news.data.first().expect("AAPL news articles");
        assert!(!article.uuid.is_empty());
        assert!(!article.title.is_empty());
        assert!(article.published_at.timestamp() > 1_000_000_000);
    }
}
