use crate::core::conversions::{i64_to_datetime, quantity_from_u64};
use crate::core::{conversions::decimal_from_f64, currency_resolver::ResolvedCurrencyUnit};
use crate::history::wire::QuoteBlock;
use paft::market::responses::history::{Candle, Ohlc};
use paft::money::PriceAmount;

use super::adjust::{AdjustmentPlan, provider_adjustment_factor};

pub fn assemble_candles(
    ts: &[i64],
    q: &QuoteBlock,
    adjustment_plan: Option<&AdjustmentPlan>,
    cum_split_after: &[f64],
    currency: &ResolvedCurrencyUnit,
) -> Vec<Candle> {
    let mut out = Vec::with_capacity(candle_capacity_upper_bound(ts, q));

    for (i, &t) in ts.iter().enumerate() {
        let Ok(ts) = i64_to_datetime(t) else {
            continue;
        };
        let getter_f64 = |v: &Vec<Option<f64>>| v.get(i).and_then(|x| *x);
        let open = getter_f64(&q.open);
        let high = getter_f64(&q.high);
        let low = getter_f64(&q.low);
        let close = getter_f64(&q.close);
        let volume0 = q.volume.get(i).and_then(|x| *x);

        let Some((mut open, mut high, mut low, mut close)) =
            raw_ohlc_values(open, high, low, close)
        else {
            continue;
        };
        let raw_close = close;

        if let Some(adjustment_plan) = adjustment_plan {
            let Some(pf) = adjustment_plan.factor_for_row(i, cum_split_after) else {
                continue;
            };

            open *= pf;
            high *= pf;
            low *= pf;
            close *= pf;
        }

        let Some((open, high, low, close)) = candle_prices(open, high, low, close, currency) else {
            continue;
        };
        out.push(Candle {
            ts,
            currency: currency.currency().clone(),
            ohlc: Ohlc::new(open, high, low, close),
            close_unadj: currency.price_amount_from_f64(raw_close),
            volume: volume0.and_then(quantity_from_u64),
            provider: (),
        });
    }

    out
}

pub fn adjustment_plan_for_series(
    q: &QuoteBlock,
    adj: &[Option<f64>],
    len: usize,
) -> AdjustmentPlan {
    let mut emitted_rows = 0usize;
    let mut provider_adjusted_rows = 0usize;
    let mut row_factors = vec![None; len];

    for (i, row_factor) in row_factors.iter_mut().enumerate().take(len) {
        let open = q.open.get(i).and_then(|value| *value);
        let high = q.high.get(i).and_then(|value| *value);
        let low = q.low.get(i).and_then(|value| *value);
        let close = q.close.get(i).and_then(|value| *value);

        let Some((_, _, _, close)) = raw_ohlc_values(open, high, low, close) else {
            continue;
        };

        emitted_rows += 1;
        if let Some(factor) =
            provider_adjustment_factor(adj.get(i).and_then(|value| *value), Some(close))
        {
            *row_factor = Some(factor);
            provider_adjusted_rows += 1;
        }
    }

    if provider_adjusted_rows == 0 {
        return AdjustmentPlan::SplitAdjusted;
    }

    if provider_adjusted_rows == emitted_rows {
        return AdjustmentPlan::ProviderAdjusted { row_factors };
    }

    AdjustmentPlan::SplitAdjusted
}

fn candle_capacity_upper_bound(ts: &[i64], q: &QuoteBlock) -> usize {
    [q.open.len(), q.high.len(), q.low.len(), q.close.len()]
        .into_iter()
        .fold(ts.len(), usize::min)
}

/// The four OHLC values of a row, or `None` when one is missing or not representable as a decimal.
fn raw_ohlc_values(
    open: Option<f64>,
    high: Option<f64>,
    low: Option<f64>,
    close: Option<f64>,
) -> Option<(f64, f64, f64, f64)> {
    let valid = |value: Option<f64>| value.filter(|value| decimal_from_f64(*value).is_some());
    Some((valid(open)?, valid(high)?, valid(low)?, valid(close)?))
}

fn candle_prices(
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    currency: &ResolvedCurrencyUnit,
) -> Option<(PriceAmount, PriceAmount, PriceAmount, PriceAmount)> {
    Some((
        currency.price_amount_from_f64(open)?,
        currency.price_amount_from_f64(high)?,
        currency.price_amount_from_f64(low)?,
        currency.price_amount_from_f64(close)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candle_capacity_upper_bound_uses_shortest_required_array() {
        let quote = QuoteBlock {
            open: vec![Some(1.0), Some(2.0), Some(3.0)],
            high: vec![Some(1.0), Some(2.0)],
            low: vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)],
            close: vec![Some(1.0)],
            volume: vec![Some(1), Some(2), Some(3), Some(4), Some(5)],
        };

        assert_eq!(candle_capacity_upper_bound(&[1, 2, 3, 4, 5], &quote), 1);
    }

    #[test]
    fn provider_adjustment_plan_carries_row_factors() {
        let quote = QuoteBlock {
            open: vec![Some(100.0), Some(101.0)],
            high: vec![Some(100.0), Some(101.0)],
            low: vec![Some(100.0), Some(101.0)],
            close: vec![Some(100.0), Some(101.0)],
            volume: vec![Some(1), Some(1)],
        };

        let plan = adjustment_plan_for_series(&quote, &[Some(50.0), Some(101.0)], 2);

        assert_eq!(
            plan.factor_for_row(0, &[1.0, 1.0]),
            Some(0.5),
            "provider factor should be computed while selecting the provider-adjusted plan"
        );
        assert_eq!(plan.factor_for_row(1, &[1.0, 1.0]), Some(1.0));
    }
}
