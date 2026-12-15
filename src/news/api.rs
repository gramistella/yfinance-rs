use serde::Serialize;
use serde_json::Value;

use crate::{
    core::{
        CallOptions, YfClient, YfError,
        client::{CacheEndpoint, normalize_symbol},
        conversions::i64_to_datetime,
        net,
    },
    news::{NewsTab, model::NewsArticle, tab_as_str, wire},
};

#[derive(Serialize)]
struct ServiceConfig<'a> {
    #[serde(rename = "snippetCount")]
    snippet_count: u32,
    s: &'a [&'a str],
}

#[derive(Serialize)]
struct NewsPayload<'a> {
    #[serde(rename = "serviceConfig")]
    service_config: ServiceConfig<'a>,
}

pub(super) async fn fetch_news(
    client: &YfClient,
    symbol: &str,
    count: u32,
    tab: NewsTab,
    options: &CallOptions,
) -> Result<Vec<NewsArticle>, YfError> {
    let symbol = normalize_symbol(symbol)?;
    let mut url = client.base_news().join("xhr/ncp").map_err(YfError::url)?;
    url.query_pairs_mut()
        .append_pair("queryRef", tab_as_str(tab))
        .append_pair("serviceKey", "ncp_fin");

    let symbols = [symbol.as_str()];
    let payload = NewsPayload {
        service_config: ServiceConfig {
            snippet_count: count,
            s: &symbols,
        },
    };

    let endpoint = format!("news_{}", tab_as_str(tab));
    let body_json = serde_json::to_string(&payload).map_err(YfError::json)?;
    let envelope: wire::NewsEnvelope = net::fetch_json_post_cached(
        client,
        &url,
        &body_json,
        net::CacheFetchConfig {
            cache_endpoint: CacheEndpoint::News,
            options,
            endpoint: &endpoint,
            fixture_key: &symbol,
            ext: "json",
            cache_validator: None,
        },
    )
    .await?;

    let articles = envelope
        .data
        .and_then(|d| d.ticker_stream)
        .and_then(|ts| ts.stream)
        .unwrap_or_default();

    Ok(articles.into_iter().filter_map(parse_article).collect())
}

/// Projects one stream item into an article, or `None` when it is an ad or lacks a required field.
fn parse_article(raw_item: Value) -> Option<NewsArticle> {
    let raw_item = serde_json::from_value::<wire::StreamItem>(raw_item).ok()?;
    if raw_item.ad.is_some() {
        return None;
    }

    let id = raw_item.id.as_ref()?.trim().to_string();
    if id.is_empty() {
        return None;
    }

    let content = raw_item.content.as_ref()?;
    let title = content.title.as_ref()?.clone();
    let published_at = chrono::DateTime::parse_from_rfc3339(content.pub_date.as_ref()?)
        .ok()
        .and_then(|date| i64_to_datetime(date.timestamp()).ok())?;
    let publisher = content
        .provider
        .as_ref()
        .and_then(|provider| provider.display_name.as_ref().cloned());
    let link = content
        .canonical_url
        .as_ref()
        .and_then(|canonical_url| canonical_url.url.as_ref().cloned());

    Some(NewsArticle {
        uuid: id,
        title,
        publisher,
        link,
        published_at,
        provider: (),
    })
}
