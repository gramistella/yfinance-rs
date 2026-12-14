use crate::{
    analysis::model::EarningsTrendRow,
    core::{
        CallOptions, YfClient, YfError,
        conversions::{
            decimal_from_f64, i64_to_datetime, string_to_period, string_to_recommendation_action,
            string_to_recommendation_grade,
        },
        currency_resolver::{
            AnalystEstimateCurrencyEvidence, CurrencyHints, ResolvedCurrency, ResolvedCurrencyUnit,
        },
        diagnostics::{nonempty, wire_raw},
        wire::{BorrowedWireValue, RawNum, WireValue},
    },
};

use super::fetch::{fetch_modules_body, parse_modules};
use super::model::{PriceTarget, RecommendationRow, RecommendationSummary, UpgradeDowngradeRow};
use super::wire::{
    EarningsEstimateNode, EarningsTrendItemNode, EpsRevisionsNode, EpsTrendNode, FinancialDataNode,
    RecommendationNode, RecommendationTrendNode, RevenueEstimateNode,
};
use paft::Decimal;
use paft::domain::ReportingPeriod;
use paft::fundamentals::analysis::{
    EarningsEstimate, EpsRevisions, EpsTrend, RecommendationAction, RecommendationGrade,
    RevenueEstimate, RevisionPoint, TrendPoint,
};
use paft::money::{Currency, Money, Price};
use std::collections::BTreeMap;

type RecommendationCounts = (
    Option<u32>,
    Option<u32>,
    Option<u32>,
    Option<u32>,
    Option<u32>,
);

fn key_from_wire(value: &WireValue<String>) -> Option<String> {
    value.as_ref().cloned()
}

fn parse_nonempty<T>(
    value: Option<&str>,
    parse: impl FnOnce(&str) -> Result<T, YfError>,
) -> Option<T> {
    nonempty(value).and_then(|value| parse(value).ok())
}

fn period_from_wire(value: &WireValue<String>) -> Option<ReportingPeriod> {
    parse_nonempty(value.as_ref().map(String::as_str), string_to_period)
}

fn decimal_opt(value: Option<f64>) -> Option<Decimal> {
    value.and_then(decimal_from_f64)
}

fn price_in(unit: Option<&ResolvedCurrencyUnit>, value: Option<f64>) -> Option<Price> {
    unit?.price_from_f64(value?)
}

fn money_in(unit: Option<&ResolvedCurrencyUnit>, value: Option<i64>) -> Option<Money> {
    unit?.money_from_i64(value?).ok()
}

/// A count that must be a finite, non-negative number within `u32`; fractions round.
fn count_from_raw_f64(value: Option<RawNum<f64>>) -> Option<u32> {
    let value = value.and_then(|value| value.raw)?;

    if !value.is_finite() || value < 0.0 || value > f64::from(u32::MAX) {
        return None;
    }

    // This cast is safe because value was checked to be finite and within u32 bounds;
    // the rounded value cannot leave those bounds for values in that closed interval.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Some(value.round() as u32)
}

fn recommendation_counts(node: &RecommendationNode) -> RecommendationCounts {
    let count = |value: &WireValue<i64>| {
        value
            .as_ref()
            .copied()
            .and_then(|value| u32::try_from(value).ok())
    };

    (
        count(&node.strong_buy),
        count(&node.buy),
        count(&node.hold),
        count(&node.sell),
        count(&node.strong_sell),
    )
}

/* ---------- Public entry points (mapping wire → public models) ---------- */

pub(super) async fn recommendation_trend(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Vec<RecommendationRow>, YfError> {
    let body = fetch_modules_body(client, symbol, "recommendationTrend", options).await?;
    let root = parse_modules(&body)?;

    let Some(trend) = root
        .recommendation_trend
        .as_ref()
        .and_then(|recommendation_trend| recommendation_trend.trend.as_ref())
    else {
        return Ok(Vec::new());
    };

    let mut rows = Vec::new();
    for n in trend {
        let Some(period) = period_from_wire(&n.period) else {
            continue;
        };

        let (strong_buy, buy, hold, sell, strong_sell) = recommendation_counts(n);

        rows.push(RecommendationRow {
            period,
            strong_buy,
            buy,
            hold,
            sell,
            strong_sell,
        });
    }

    Ok(rows)
}

pub(super) async fn recommendation_summary(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<RecommendationSummary, YfError> {
    let body =
        fetch_modules_body(client, symbol, "recommendationTrend,financialData", options).await?;
    let root = parse_modules(&body)?;

    Ok(map_recommendation_summary(&root.recommendation_trend, &root.financial_data).0)
}

/// Maps the summary and reports whether the trend module was present, which `Ticker::info`
/// uses to leave the summary out.
fn map_recommendation_summary(
    recommendation_trend: &BorrowedWireValue<'_, RecommendationTrendNode<'_>>,
    financial_data: &BorrowedWireValue<'_, FinancialDataNode>,
) -> (RecommendationSummary, bool) {
    let trend = recommendation_trend
        .as_ref()
        .and_then(|recommendation_trend| recommendation_trend.trend.as_ref());
    let latest = trend.and_then(|trend| trend.first());

    let (latest_period, sb, b, h, s, ss) = if let Some(t) = latest {
        let (sb, b, h, s, ss) = recommendation_counts(t);
        (period_from_wire(&t.period), sb, b, h, s, ss)
    } else {
        (None, None, None, None, None, None)
    };

    let fd = financial_data.as_ref();
    let mean = fd.and_then(|fd| wire_raw(&fd.recommendation_mean));
    let mean_rating_text = fd.and_then(|fd| fd.recommendation_key.as_ref().cloned());

    (
        RecommendationSummary {
            latest_period,
            strong_buy: sb,
            buy: b,
            hold: h,
            sell: s,
            strong_sell: ss,
            mean: decimal_opt(mean),
            mean_rating_text,
        },
        trend.is_some(),
    )
}

pub(super) async fn upgrades_downgrades(
    client: &YfClient,
    symbol: &str,
    options: &CallOptions,
) -> Result<Vec<UpgradeDowngradeRow>, YfError> {
    let body = fetch_modules_body(client, symbol, "upgradeDowngradeHistory", options).await?;
    let root = parse_modules(&body)?;

    let Some(hist) = root
        .upgrade_downgrade_history
        .as_ref()
        .and_then(|upgrade_downgrade_history| upgrade_downgrade_history.history.as_ref())
    else {
        return Ok(Vec::new());
    };

    let mut rows = Vec::new();
    for h in hist {
        let firm = key_from_wire(&h.firm);
        let Some(ts) = h
            .epoch_grade_date
            .as_ref()
            .copied()
            .and_then(|ts| i64_to_datetime(ts).ok())
        else {
            continue;
        };
        let from_grade = parse_nonempty::<RecommendationGrade>(
            h.from_grade.as_ref().map(String::as_str),
            string_to_recommendation_grade,
        );
        let to_grade = parse_nonempty::<RecommendationGrade>(
            h.to_grade.as_ref().map(String::as_str),
            string_to_recommendation_grade,
        );
        // A blank action falls back to the grade change.
        let action_value = nonempty(h.action.as_ref().map(String::as_str))
            .or_else(|| nonempty(h.grade_change.as_ref().map(String::as_str)));
        let action =
            parse_nonempty::<RecommendationAction>(action_value, string_to_recommendation_action);

        rows.push(UpgradeDowngradeRow {
            ts,
            firm,
            from_grade,
            to_grade,
            action,
        });
    }

    rows.sort_by_key(|r| r.ts);
    Ok(rows)
}

pub(super) async fn analyst_price_target(
    client: &YfClient,
    symbol: &str,
    override_currency: Option<Currency>,
    options: &CallOptions,
) -> Result<PriceTarget, YfError> {
    let body = fetch_modules_body(client, symbol, "financialData", options).await?;
    let root = parse_modules(&body)?;
    Ok(map_analyst_price_target(
        client,
        symbol,
        override_currency,
        &root.financial_data,
        options,
    )
    .await
    .unwrap_or_default())
}

/// Maps the price target, or `None` when the financial data module is missing or invalid.
async fn map_analyst_price_target(
    client: &YfClient,
    symbol: &str,
    override_currency: Option<Currency>,
    financial_data: &BorrowedWireValue<'_, FinancialDataNode>,
    options: &CallOptions,
) -> Option<PriceTarget> {
    let fd = financial_data.as_ref()?;

    let financial_currency = fd.financial_currency.as_ref().cloned();
    client.store_currency_hints(
        symbol,
        CurrencyHints::from_quote_summary_financial(financial_currency.as_deref()),
    );

    let mean = wire_raw(&fd.target_mean_price);
    let high = wire_raw(&fd.target_high_price);
    let low = wire_raw(&fd.target_low_price);
    let unit = if [mean, high, low].iter().any(Option::is_some) {
        client
            .resolve_analyst_price_target_currency(symbol, override_currency, options)
            .await
            .ok()
            .map(ResolvedCurrency::into_unit)
    } else {
        None
    };

    Some(PriceTarget {
        mean: price_in(unit.as_ref(), mean),
        high: price_in(unit.as_ref(), high),
        low: price_in(unit.as_ref(), low),
        number_of_analysts: count_from_raw_f64(fd.number_of_analyst_opinions.as_ref().copied()),
    })
}

pub(super) async fn price_target_and_recommendation_summary_from_quote_summary_raw(
    client: &YfClient,
    symbol: &str,
    override_currency: Option<Currency>,
    raw: &serde_json::value::RawValue,
    options: &CallOptions,
) -> Result<super::InfoAnalysisParts, YfError> {
    let root: super::wire::V10Result<'_> =
        serde_json::from_str(raw.get()).map_err(YfError::json)?;
    Ok(map_price_target_and_recommendation_summary(
        client,
        symbol,
        override_currency,
        &root,
        options,
    )
    .await)
}

async fn map_price_target_and_recommendation_summary(
    client: &YfClient,
    symbol: &str,
    override_currency: Option<Currency>,
    root: &super::wire::V10Result<'_>,
    options: &CallOptions,
) -> super::InfoAnalysisParts {
    let price_target = map_analyst_price_target(
        client,
        symbol,
        override_currency,
        &root.financial_data,
        options,
    )
    .await;
    let (summary, has_trend) =
        map_recommendation_summary(&root.recommendation_trend, &root.financial_data);

    super::InfoAnalysisParts {
        price_target,
        recommendation_summary: has_trend.then_some(summary),
    }
}

struct AnalystCurrencyResolver<'a> {
    client: &'a YfClient,
    symbol: &'a str,
    override_currency: Option<Currency>,
    options: &'a CallOptions,
}

impl AnalystCurrencyResolver<'_> {
    /// The resolved unit, or `None` when the currency cannot be resolved (money fields are then omitted).
    async fn resolve(
        &self,
        evidence: AnalystEstimateCurrencyEvidence<'_>,
    ) -> Option<ResolvedCurrencyUnit> {
        self.client
            .resolve_analyst_estimate_currency(
                self.symbol,
                self.override_currency.clone(),
                evidence,
                self.options,
            )
            .await
            .ok()
            .map(ResolvedCurrency::into_unit)
    }
}

#[derive(Clone, Copy)]
enum AnalystCurrencyField {
    Earnings,
    Revenue,
    EpsTrend,
}

impl AnalystCurrencyField {
    const fn evidence(self, code: Option<&str>) -> AnalystEstimateCurrencyEvidence<'_> {
        match self {
            Self::Earnings => AnalystEstimateCurrencyEvidence::Earnings(code),
            Self::Revenue => AnalystEstimateCurrencyEvidence::Revenue(code),
            Self::EpsTrend => AnalystEstimateCurrencyEvidence::EpsTrend(code),
        }
    }

    fn direct_code(self, raw: &RawEarningsTrendItem) -> Option<&str> {
        match self {
            Self::Earnings => raw.earnings.currency.as_deref(),
            Self::Revenue => raw.revenue.currency.as_deref(),
            Self::EpsTrend => raw.eps_trend.currency.as_deref(),
        }
    }

    fn has_values(self, raw: &RawEarningsTrendItem) -> bool {
        match self {
            Self::Earnings => raw.earnings.price_values().iter().any(Option::is_some),
            Self::Revenue => raw.revenue.money_values().iter().any(Option::is_some),
            Self::EpsTrend => raw.eps_trend.price_values().iter().any(Option::is_some),
        }
    }
}

#[derive(Default)]
struct AnalystCurrencyGroups {
    currencies: BTreeMap<Option<String>, Option<ResolvedCurrencyUnit>>,
}

impl AnalystCurrencyGroups {
    fn currency_for(&self, code: Option<&str>) -> Option<&ResolvedCurrencyUnit> {
        self.currencies
            .get(&currency_group_key(code))
            .and_then(Option::as_ref)
    }
}

struct ValidEarningsTrendItem {
    period: ReportingPeriod,
    raw: RawEarningsTrendItem,
}

async fn resolve_analyst_currency_groups(
    resolver: &AnalystCurrencyResolver<'_>,
    rows: &[ValidEarningsTrendItem],
    field: AnalystCurrencyField,
) -> AnalystCurrencyGroups {
    let mut groups = AnalystCurrencyGroups::default();

    for row in rows {
        if !field.has_values(&row.raw) {
            continue;
        }

        let key = currency_group_key(field.direct_code(&row.raw));
        if groups.currencies.contains_key(&key) {
            continue;
        }

        let currency = resolver.resolve(field.evidence(key.as_deref())).await;
        groups.currencies.insert(key, currency);
    }

    groups
}

fn currency_group_key(code: Option<&str>) -> Option<String> {
    nonempty(code).map(str::to_owned)
}

#[derive(Default)]
struct RawEarningsEstimate {
    currency: Option<String>,
    avg: Option<f64>,
    low: Option<f64>,
    high: Option<f64>,
    year_ago_eps: Option<f64>,
    num_analysts: Option<RawNum<f64>>,
    growth: Option<f64>,
}

impl RawEarningsEstimate {
    const fn price_values(&self) -> [Option<f64>; 4] {
        [self.avg, self.low, self.high, self.year_ago_eps]
    }

    fn from_wire(node: &BorrowedWireValue<'_, EarningsEstimateNode>) -> Self {
        let Some(node) = node.as_ref() else {
            return Self::default();
        };

        Self {
            currency: node.earnings_currency.as_ref().cloned(),
            avg: wire_raw(&node.avg),
            low: wire_raw(&node.low),
            high: wire_raw(&node.high),
            year_ago_eps: wire_raw(&node.year_ago_eps),
            num_analysts: node.num_analysts.as_ref().copied(),
            growth: wire_raw(&node.growth),
        }
    }
}

#[derive(Default)]
struct RawRevenueEstimate {
    currency: Option<String>,
    avg: Option<i64>,
    low: Option<i64>,
    high: Option<i64>,
    year_ago_revenue: Option<i64>,
    num_analysts: Option<RawNum<f64>>,
    growth: Option<f64>,
}

impl RawRevenueEstimate {
    const fn money_values(&self) -> [Option<i64>; 4] {
        [self.avg, self.low, self.high, self.year_ago_revenue]
    }

    fn from_wire(node: &BorrowedWireValue<'_, RevenueEstimateNode>) -> Self {
        let Some(node) = node.as_ref() else {
            return Self::default();
        };

        Self {
            currency: node.revenue_currency.as_ref().cloned(),
            avg: wire_raw(&node.avg),
            low: wire_raw(&node.low),
            high: wire_raw(&node.high),
            year_ago_revenue: wire_raw(&node.year_ago_revenue),
            num_analysts: node.num_analysts.as_ref().copied(),
            growth: wire_raw(&node.growth),
        }
    }
}

#[derive(Default)]
struct RawEpsTrend {
    currency: Option<String>,
    current: Option<f64>,
    seven_days_ago: Option<f64>,
    thirty_days_ago: Option<f64>,
    sixty_days_ago: Option<f64>,
    ninety_days_ago: Option<f64>,
}

impl RawEpsTrend {
    const fn price_values(&self) -> [Option<f64>; 5] {
        [
            self.current,
            self.seven_days_ago,
            self.thirty_days_ago,
            self.sixty_days_ago,
            self.ninety_days_ago,
        ]
    }

    fn from_wire(node: &BorrowedWireValue<'_, EpsTrendNode>) -> Self {
        let Some(node) = node.as_ref() else {
            return Self::default();
        };

        Self {
            currency: node.eps_trend_currency.as_ref().cloned(),
            current: wire_raw(&node.current),
            seven_days_ago: wire_raw(&node.seven_days_ago),
            thirty_days_ago: wire_raw(&node.thirty_days_ago),
            sixty_days_ago: wire_raw(&node.sixty_days_ago),
            ninety_days_ago: wire_raw(&node.ninety_days_ago),
        }
    }
}

#[derive(Default)]
struct RawEpsRevisions {
    up_7d: Option<RawNum<f64>>,
    up_30d: Option<RawNum<f64>>,
    down_7d: Option<RawNum<f64>>,
    down_30d: Option<RawNum<f64>>,
}

impl RawEpsRevisions {
    fn from_wire(node: &BorrowedWireValue<'_, EpsRevisionsNode>) -> Self {
        let Some(node) = node.as_ref() else {
            return Self::default();
        };

        Self {
            up_7d: node.up_last_7_days.as_ref().copied(),
            up_30d: node.up_last_30_days.as_ref().copied(),
            down_7d: node.down_last_7_days.as_ref().copied(),
            down_30d: node.down_last_30_days.as_ref().copied(),
        }
    }
}

struct RawEarningsTrendItem {
    growth: Option<f64>,
    earnings: RawEarningsEstimate,
    revenue: RawRevenueEstimate,
    eps_trend: RawEpsTrend,
    eps_revisions: RawEpsRevisions,
}

impl RawEarningsTrendItem {
    fn from_node(node: &EarningsTrendItemNode<'_>) -> Self {
        Self {
            growth: wire_raw(&node.growth),
            earnings: RawEarningsEstimate::from_wire(&node.earnings_estimate),
            revenue: RawRevenueEstimate::from_wire(&node.revenue_estimate),
            eps_trend: RawEpsTrend::from_wire(&node.eps_trend),
            eps_revisions: RawEpsRevisions::from_wire(&node.eps_revisions),
        }
    }
}

#[derive(Clone, Copy)]
struct EarningsTrendUnits<'a> {
    earnings: Option<&'a ResolvedCurrencyUnit>,
    revenue: Option<&'a ResolvedCurrencyUnit>,
    eps: Option<&'a ResolvedCurrencyUnit>,
}

fn project_earnings_estimate(
    raw: &RawEarningsEstimate,
    unit: Option<&ResolvedCurrencyUnit>,
) -> EarningsEstimate {
    EarningsEstimate {
        avg: price_in(unit, raw.avg),
        low: price_in(unit, raw.low),
        high: price_in(unit, raw.high),
        year_ago_eps: price_in(unit, raw.year_ago_eps),
        num_analysts: count_from_raw_f64(raw.num_analysts),
        growth: decimal_opt(raw.growth),
    }
}

fn project_revenue_estimate(
    raw: &RawRevenueEstimate,
    unit: Option<&ResolvedCurrencyUnit>,
) -> RevenueEstimate {
    RevenueEstimate {
        avg: money_in(unit, raw.avg),
        low: money_in(unit, raw.low),
        high: money_in(unit, raw.high),
        year_ago_revenue: money_in(unit, raw.year_ago_revenue),
        num_analysts: count_from_raw_f64(raw.num_analysts),
        growth: decimal_opt(raw.growth),
    }
}

fn project_eps_trend(raw: &RawEpsTrend, unit: Option<&ResolvedCurrencyUnit>) -> EpsTrend {
    let historical = [
        ("7d", raw.seven_days_ago),
        ("30d", raw.thirty_days_ago),
        ("60d", raw.sixty_days_ago),
        ("90d", raw.ninety_days_ago),
    ]
    .into_iter()
    .filter_map(|(period, value)| {
        let value = price_in(unit, value)?;
        TrendPoint::try_new_str(period, value).ok()
    })
    .collect();

    EpsTrend {
        current: price_in(unit, raw.current),
        historical,
    }
}

/// A revision point needs both the up and the down count; a lone count is dropped.
fn revision_point(period: &str, up: Option<u32>, down: Option<u32>) -> Option<RevisionPoint> {
    RevisionPoint::try_new_str(period, up?, down?).ok()
}

fn project_eps_revisions(raw: &RawEpsRevisions) -> EpsRevisions {
    let historical = [
        revision_point(
            "7d",
            count_from_raw_f64(raw.up_7d),
            count_from_raw_f64(raw.down_7d),
        ),
        revision_point(
            "30d",
            count_from_raw_f64(raw.up_30d),
            count_from_raw_f64(raw.down_30d),
        ),
    ]
    .into_iter()
    .flatten()
    .collect();

    EpsRevisions { historical }
}

fn project_earnings_trend_row(
    period: ReportingPeriod,
    raw: &RawEarningsTrendItem,
    units: EarningsTrendUnits<'_>,
) -> EarningsTrendRow {
    EarningsTrendRow {
        period,
        growth: decimal_opt(raw.growth),
        earnings_estimate: project_earnings_estimate(&raw.earnings, units.earnings),
        revenue_estimate: project_revenue_estimate(&raw.revenue, units.revenue),
        eps_trend: project_eps_trend(&raw.eps_trend, units.eps),
        eps_revisions: project_eps_revisions(&raw.eps_revisions),
    }
}

pub(super) async fn earnings_trend(
    client: &YfClient,
    symbol: &str,
    override_currency: Option<Currency>,
    options: &CallOptions,
) -> Result<Vec<EarningsTrendRow>, YfError> {
    let body = fetch_modules_body(client, symbol, "earningsTrend", options).await?;
    let root = parse_modules(&body)?;

    let Some(trend) = root
        .earnings_trend
        .as_ref()
        .and_then(|earnings_trend| earnings_trend.trend.as_ref())
    else {
        return Ok(Vec::new());
    };

    let currency_resolver = AnalystCurrencyResolver {
        client,
        symbol,
        override_currency,
        options,
    };

    let valid_rows: Vec<ValidEarningsTrendItem> = trend
        .iter()
        .filter_map(|item| {
            Some(ValidEarningsTrendItem {
                period: period_from_wire(&item.period)?,
                raw: RawEarningsTrendItem::from_node(item),
            })
        })
        .collect();

    let earnings_currencies = resolve_analyst_currency_groups(
        &currency_resolver,
        &valid_rows,
        AnalystCurrencyField::Earnings,
    )
    .await;
    let revenue_currencies = resolve_analyst_currency_groups(
        &currency_resolver,
        &valid_rows,
        AnalystCurrencyField::Revenue,
    )
    .await;
    let eps_currencies = resolve_analyst_currency_groups(
        &currency_resolver,
        &valid_rows,
        AnalystCurrencyField::EpsTrend,
    )
    .await;

    Ok(valid_rows
        .into_iter()
        .map(|item| {
            let raw = item.raw;
            project_earnings_trend_row(
                item.period,
                &raw,
                EarningsTrendUnits {
                    earnings: earnings_currencies.currency_for(raw.earnings.currency.as_deref()),
                    revenue: revenue_currencies.currency_for(raw.revenue.currency.as_deref()),
                    eps: eps_currencies.currency_for(raw.eps_trend.currency.as_deref()),
                },
            )
        })
        .collect())
}
