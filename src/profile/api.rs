//! quoteSummary v10 API path for profiles.

use crate::{
    YfClient, YfError,
    core::{
        CallOptions,
        currency_resolver::CurrencyHints,
        quotesummary,
        wire::{BorrowedWireValue, WireValue},
    },
};
use paft::domain::Isin;
use serde::Deserialize;

use super::{Address, Company, Fund, Profile, YahooProfileKind, resolve_fund_kind};

pub(crate) async fn load_from_quote_summary_api(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Profile, YfError> {
    let body = quotesummary::fetch_body(
        client,
        symbol,
        "assetProfile,quoteType,fundProfile",
        "profile",
        options,
    )
    .await?;
    let first: V10Result<'_> = quotesummary::parse_module_result(&body)?;

    load_from_quote_summary_result(client, symbol, &first)
}

pub(super) fn load_from_quote_summary_result(
    client: &YfClient,
    symbol: &str,
    first: &V10Result<'_>,
) -> Result<Profile, YfError> {
    let base = profile_base(symbol, first)?;
    match base.kind {
        YahooProfileKind::Company => {
            map_company_profile(client, symbol, first, base.name, base.exchange)
        }
        YahooProfileKind::Fund(fund_quote_kind) => map_fund_profile(
            client,
            symbol,
            first,
            base.name,
            base.exchange,
            fund_quote_kind,
        ),
    }
}

struct ProfileBase<'a> {
    kind: YahooProfileKind,
    name: String,
    exchange: Option<&'a str>,
}

fn profile_base<'a>(symbol: &str, first: &'a V10Result<'_>) -> Result<ProfileBase<'a>, YfError> {
    let Some(quote_type) = first.quote_type.as_ref() else {
        return Err(YfError::MissingData("quoteType missing".into()));
    };

    let kind = quote_type
        .quote_type
        .as_ref()
        .cloned()
        .ok_or_else(|| YfError::MissingData("quoteType.quoteType missing".into()))?;
    let long_name = quote_type.long_name.as_ref().cloned();
    let short_name = quote_type.short_name.as_ref().cloned();
    let exchange = quote_type.exchange.as_ref();
    let name = long_name
        .or(short_name)
        .unwrap_or_else(|| symbol.to_string());

    Ok(ProfileBase {
        kind: YahooProfileKind::from_quote_type(&kind)?,
        name,
        exchange: exchange.map(String::as_str),
    })
}

fn map_company_profile(
    client: &YfClient,
    symbol: &str,
    first: &V10Result<'_>,
    name: String,
    exchange: Option<&str>,
) -> Result<Profile, YfError> {
    let Some(sp) = first.asset_profile.as_ref() else {
        return Err(YfError::MissingData("assetProfile missing".into()));
    };
    let address = map_address(sp);
    client.store_currency_hints(
        symbol,
        CurrencyHints::from_profile(
            address.country.as_deref(),
            exchange,
            Some(YahooProfileKind::Company.quote_type()),
        ),
    );

    let isin = sp.isin.as_ref().cloned();
    let isin = optional_isin(isin);

    Ok(Profile::Company(Company {
        name,
        sector: sp.sector.as_ref().cloned(),
        industry: sp.industry.as_ref().cloned(),
        website: sp.website.as_ref().cloned(),
        summary: sp.long_business_summary.as_ref().cloned(),
        address: Some(address),
        isin,
    }))
}

fn map_address(sp: &V10AssetProfile) -> Address {
    Address {
        street1: sp.address1.as_ref().cloned(),
        street2: sp.address2.as_ref().cloned(),
        city: sp.city.as_ref().cloned(),
        state: sp.state.as_ref().cloned(),
        country: sp.country.as_ref().cloned(),
        zip: sp.zip.as_ref().cloned(),
    }
}

fn map_fund_profile(
    client: &YfClient,
    symbol: &str,
    first: &V10Result<'_>,
    name: String,
    exchange: Option<&str>,
    fund_quote_kind: super::FundQuoteKind,
) -> Result<Profile, YfError> {
    let Some(fp) = first.fund_profile.as_ref() else {
        return Err(YfError::MissingData("fundProfile missing".into()));
    };
    client.store_currency_hints(
        symbol,
        CurrencyHints::from_profile(None, exchange, Some(fund_quote_kind.quote_type())),
    );

    let isin = fp.isin.as_ref().cloned();
    let isin = optional_isin(isin);
    let legal_type = fp.legal_type.as_ref().cloned();

    Ok(Profile::Fund(Fund {
        name,
        family: fp.family.as_ref().cloned(),
        kind: resolve_fund_kind(legal_type, fund_quote_kind)?,
        isin,
    }))
}

fn optional_isin(value: Option<String>) -> Option<Isin> {
    value.and_then(|value| Isin::new(&value).ok())
}

/* --------- Minimal serde mapping for the API JSON --------- */

#[derive(Deserialize)]
pub(super) struct V10Result<'a> {
    #[serde(rename = "assetProfile", default, borrow)]
    asset_profile: BorrowedWireValue<'a, V10AssetProfile>,
    #[serde(rename = "fundProfile", default, borrow)]
    fund_profile: BorrowedWireValue<'a, V10FundProfile>,
    #[serde(rename = "quoteType", default, borrow)]
    quote_type: BorrowedWireValue<'a, V10QuoteType>,
}

#[derive(Deserialize)]
struct V10AssetProfile {
    #[serde(default)]
    address1: WireValue<String>,
    #[serde(default)]
    address2: WireValue<String>,
    #[serde(default)]
    city: WireValue<String>,
    #[serde(default)]
    state: WireValue<String>,
    #[serde(default)]
    country: WireValue<String>,
    #[serde(default)]
    zip: WireValue<String>,
    #[serde(default)]
    sector: WireValue<String>,
    #[serde(default)]
    industry: WireValue<String>,
    #[serde(default)]
    website: WireValue<String>,
    #[serde(rename = "longBusinessSummary")]
    #[serde(default)]
    long_business_summary: WireValue<String>,
    #[serde(default)]
    isin: WireValue<String>,
}

#[derive(Deserialize)]
struct V10FundProfile {
    #[serde(rename = "legalType")]
    #[serde(default)]
    legal_type: WireValue<String>,
    #[serde(default)]
    family: WireValue<String>,
    #[serde(default)]
    isin: WireValue<String>,
}

#[derive(Deserialize)]
struct V10QuoteType {
    #[serde(default)]
    exchange: WireValue<String>,

    #[serde(rename = "quoteType")]
    #[serde(default)]
    quote_type: WireValue<String>,
    #[serde(rename = "longName")]
    #[serde(default)]
    long_name: WireValue<String>,
    #[serde(rename = "shortName")]
    #[serde(default)]
    short_name: WireValue<String>,
}
