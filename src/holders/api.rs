use super::model::{
    InsiderRosterHolder, InsiderTransaction, InstitutionalHolder, MajorHolder,
    NetSharePurchaseActivity,
};
use super::wire::{
    InsiderRosterHolderNode, InsiderTransactionNode, InstitutionalHolderNode, OwnershipNode,
    V10Result,
};
use crate::core::{
    CallOptions, YfClient, YfError,
    conversions::{
        decimal_from_f64, i64_to_date, string_to_insider_position, string_to_period,
        string_to_transaction_type,
    },
    currency_resolver::{ResolvedCurrencyUnit, TradingCurrencyEvidence},
    diagnostics::{WireRaw, nonempty, nonempty_string},
    quotesummary,
    wire::{RawDate, WireField},
};
use chrono::NaiveDate;
use paft::{Fraction, fundamentals::holders::TransactionType};

const INSTITUTION_OWNERSHIP_MODULE: &str = "institutionOwnership";
const FUND_OWNERSHIP_MODULE: &str = "fundOwnership";
const MAJOR_HOLDERS_MODULE: &str = "majorHoldersBreakdown";
const INSIDER_TRANSACTIONS_MODULE: &str = "insiderTransactions";
const INSIDER_HOLDERS_MODULE: &str = "insiderHolders";
const NET_SHARE_PURCHASE_ACTIVITY_MODULE: &str = "netSharePurchaseActivity";

async fn fetch_holders_modules(
    client: &YfClient,
    symbol: &str,
    modules: &str,
    options: &CallOptions,
) -> Result<V10Result, YfError> {
    quotesummary::fetch_module_result(client, symbol, modules, "holders", options).await
}

/// The raw number of a wire field, or `None` when it is absent or malformed.
fn wire_raw<T: Copy + WireRaw>(value: &impl WireField<T>) -> Option<T::Raw> {
    value.as_ref().copied().and_then(WireRaw::raw)
}

fn wire_fraction(value: &impl WireField<crate::core::wire::RawNum<f64>>) -> Option<Fraction> {
    let decimal = decimal_from_f64(wire_raw(value)?)?;
    Fraction::new(decimal).ok()
}

fn wire_date(value: &impl WireField<RawDate>) -> Option<NaiveDate> {
    i64_to_date(wire_raw(value)?).ok()
}

pub(super) async fn major_holders(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Vec<MajorHolder>, YfError> {
    let root = fetch_holders_modules(client, symbol, MAJOR_HOLDERS_MODULE, options).await?;
    let Some(breakdown) = root.major_holders_breakdown else {
        return Ok(Vec::new());
    };

    let categories = [
        ("% of Shares Held by All Insiders", &breakdown.insiders),
        ("% of Shares Held by Institutions", &breakdown.institutions),
        (
            "% of Float Held by Institutions",
            &breakdown.institutions_float,
        ),
    ];
    Ok(categories
        .into_iter()
        .filter_map(|(category, value)| {
            Some(MajorHolder {
                category: category.into(),
                value: wire_fraction(value)?,
            })
        })
        .collect())
}

fn raw_field_present(value: &serde_json::Value, field: &'static str) -> bool {
    value
        .get(field)
        .and_then(|value| value.get("raw"))
        .is_some_and(|value| !value.is_null())
}

async fn map_ownership_list(
    client: &YfClient,
    symbol: &str,
    node: Option<OwnershipNode>,
    options: &CallOptions,
) -> Vec<InstitutionalHolder> {
    let Some(holders) = node.and_then(|node| node.ownership_list) else {
        return Vec::new();
    };

    let unit = optional_holder_value_currency(
        client,
        symbol,
        holders.iter().any(|h| raw_field_present(h, "value")),
        options,
    )
    .await;

    holders
        .into_iter()
        .filter_map(|h| {
            let h = serde_json::from_value::<InstitutionalHolderNode>(h).ok()?;
            let holder = nonempty_string(h.organization)?;
            let date_reported = wire_date(&h.date_reported)?;
            let value =
                wire_raw(&h.value).and_then(|value| unit.as_ref()?.money_from_u64(value).ok());

            Some(InstitutionalHolder {
                holder,
                shares: wire_raw(&h.shares),
                date_reported,
                pct_held: wire_fraction(&h.pct_held),
                value,
            })
        })
        .collect()
}

/// The unit holder values are priced in, or `None` when none is needed or it cannot be resolved.
async fn optional_holder_value_currency(
    client: &YfClient,
    symbol: &str,
    needed: bool,
    options: &CallOptions,
) -> Option<ResolvedCurrencyUnit> {
    if !needed {
        return None;
    }

    client
        .resolve_trading_currency(symbol, None, TradingCurrencyEvidence::None, options)
        .await
        .ok()
        .map(|resolved| resolved.into_unit().major_unit())
}

pub(super) async fn institutional_holders(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Vec<InstitutionalHolder>, YfError> {
    let root = fetch_holders_modules(client, symbol, INSTITUTION_OWNERSHIP_MODULE, options).await?;
    Ok(map_ownership_list(client, symbol, root.institution_ownership, options).await)
}

pub(super) async fn mutual_fund_holders(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Vec<InstitutionalHolder>, YfError> {
    let root = fetch_holders_modules(client, symbol, FUND_OWNERSHIP_MODULE, options).await?;
    Ok(map_ownership_list(client, symbol, root.fund_ownership, options).await)
}

pub(super) async fn insider_transactions(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Vec<InsiderTransaction>, YfError> {
    let root = fetch_holders_modules(client, symbol, INSIDER_TRANSACTIONS_MODULE, options).await?;
    let Some(transactions) = root.insider_transactions.and_then(|node| node.transactions) else {
        return Ok(Vec::new());
    };

    let unit = optional_holder_value_currency(
        client,
        symbol,
        transactions.iter().any(|t| raw_field_present(t, "value")),
        options,
    )
    .await;

    Ok(transactions
        .into_iter()
        .filter_map(|t| {
            let t = serde_json::from_value::<InsiderTransactionNode>(t).ok()?;
            let inferred_transaction_type = infer_blank_insider_transaction_type(&t);
            let insider = nonempty_string(t.insider)?;
            let position = string_to_insider_position(nonempty(t.position.as_deref())?).ok()?;
            let transaction_type = match inferred_transaction_type {
                Some(transaction_type) => transaction_type,
                None => string_to_transaction_type(nonempty(t.transaction.as_deref())?).ok()?,
            };
            let transaction_date = wire_date(&t.start_date)?;
            let value =
                wire_raw(&t.value).and_then(|value| unit.as_ref()?.money_from_u64(value).ok());

            Some(InsiderTransaction {
                insider,
                position,
                transaction_type,
                shares: wire_raw(&t.shares),
                value,
                transaction_date,
                url: nonempty_string(t.url),
            })
        })
        .collect())
}

fn infer_blank_insider_transaction_type(t: &InsiderTransactionNode) -> Option<TransactionType> {
    let blank_text = t
        .transaction
        .as_deref()
        .is_none_or(|transaction| transaction.trim().is_empty());
    let positive_shares = t
        .shares
        .as_ref()
        .and_then(|shares| shares.raw)
        .is_some_and(|shares| shares > 0);
    let no_value = t.value.as_ref().and_then(|value| value.raw).is_none();

    if blank_text && positive_shares && no_value {
        Some(TransactionType::Exercise)
    } else {
        None
    }
}

pub(super) async fn insider_roster_holders(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Vec<InsiderRosterHolder>, YfError> {
    let root = fetch_holders_modules(client, symbol, INSIDER_HOLDERS_MODULE, options).await?;
    let Some(holders) = root.insider_holders.and_then(|node| node.holders) else {
        return Ok(Vec::new());
    };

    Ok(holders
        .into_iter()
        .filter_map(|h| {
            let h = serde_json::from_value::<InsiderRosterHolderNode>(h).ok()?;
            Some(InsiderRosterHolder {
                name: nonempty_string(h.name)?,
                position: string_to_insider_position(nonempty(h.relation.as_deref())?).ok()?,
                most_recent_transaction: string_to_transaction_type(nonempty(
                    h.most_recent_transaction.as_deref(),
                )?)
                .ok()?,
                latest_transaction_date: wire_date(&h.latest_transaction_date)?,
                shares_owned_directly: wire_raw(&h.shares_owned_directly),
                position_direct_date: wire_date(&h.position_direct_date)?,
            })
        })
        .collect())
}

pub(super) async fn net_share_purchase_activity(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Option<NetSharePurchaseActivity>, YfError> {
    let root =
        fetch_holders_modules(client, symbol, NET_SHARE_PURCHASE_ACTIVITY_MODULE, options).await?;
    let Some(n) = root.net_share_purchase_activity else {
        return Ok(None);
    };
    let Some(period) = nonempty(n.period.as_deref()).and_then(|p| string_to_period(p).ok()) else {
        return Ok(None);
    };

    Ok(Some(NetSharePurchaseActivity {
        period,
        buy_shares: wire_raw(&n.buy_info_shares),
        buy_count: wire_raw(&n.buy_info_count),
        sell_shares: wire_raw(&n.sell_info_shares),
        sell_count: wire_raw(&n.sell_info_count),
        net_shares: wire_raw(&n.net_info_shares),
        net_count: wire_raw(&n.net_info_count),
        total_insider_shares: wire_raw(&n.total_insider_shares),
        net_percent_insider_shares: wire_raw(&n.net_percent_insider_shares)
            .and_then(decimal_from_f64),
    }))
}
