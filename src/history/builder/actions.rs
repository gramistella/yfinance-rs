use crate::core::{conversions::i64_to_date, currency_resolver::ResolvedCurrencyUnit};
use crate::history::wire::Events;
use paft::Decimal;
use paft::market::action::Action;
use std::num::NonZeroU32;

pub(super) type ExtractedActions = (Vec<Action>, Vec<(i64, SplitRatio)>);

#[derive(Clone, Copy, Debug)]
pub(super) struct SplitRatio {
    numerator: NonZeroU32,
    denominator: NonZeroU32,
}

impl SplitRatio {
    const fn new(numerator: NonZeroU32, denominator: NonZeroU32) -> Self {
        Self {
            numerator,
            denominator,
        }
    }

    pub(super) const fn numerator(self) -> NonZeroU32 {
        self.numerator
    }

    pub(super) const fn denominator(self) -> NonZeroU32 {
        self.denominator
    }

    pub(super) fn as_f64(self) -> f64 {
        f64::from(self.numerator.get()) / f64::from(self.denominator.get())
    }
}

pub fn extract_actions(
    events: Option<&Events>,
    default_currency: Option<&ResolvedCurrencyUnit>,
) -> ExtractedActions {
    let mut out: Vec<Action> = Vec::new();
    let mut split_events: Vec<(i64, SplitRatio)> = Vec::new();

    let Some(ev) = events else {
        return (out, split_events);
    };

    for (k, d) in ev.dividends.iter().flatten() {
        let Some((date, amount)) =
            priced_event(k, d.date, d.amount, d.currency.as_deref(), default_currency)
        else {
            continue;
        };
        out.push(Action::Dividend { date, amount });
    }

    for (k, g) in ev.capital_gains.iter().flatten() {
        let Some((date, gain)) =
            priced_event(k, g.date, g.amount, g.currency.as_deref(), default_currency)
        else {
            continue;
        };
        out.push(Action::CapitalGain { date, gain });
    }

    for (k, s) in ev.splits.iter().flatten() {
        let Some(ts) = event_timestamp(k, s.date) else {
            continue;
        };
        let Ok(date) = i64_to_date(ts) else {
            continue;
        };
        let Some(split_ratio) = normalize_split_event(s) else {
            continue;
        };

        out.push(Action::Split {
            date,
            numerator: split_ratio.numerator(),
            denominator: split_ratio.denominator(),
        });

        split_events.push((ts, split_ratio));
    }

    out.sort_by_key(action_sort_key);
    split_events.sort_by_key(|(ts, _)| *ts);

    (out, split_events)
}

/// The date and priced amount of a dividend or capital gain, or `None` when the event has no
/// usable date, amount or currency.
fn priced_event(
    key: &str,
    date: Option<i64>,
    amount: Option<f64>,
    code: Option<&str>,
    default_currency: Option<&ResolvedCurrencyUnit>,
) -> Option<(chrono::NaiveDate, paft::money::Price)> {
    let date = i64_to_date(event_timestamp(key, date)?).ok()?;
    let currency = event_currency(code, default_currency)?;
    Some((date, currency.price_from_f64(amount?)?))
}

const fn action_sort_key(action: &Action) -> (bool, chrono::NaiveDate) {
    match action {
        Action::Dividend { date, .. }
        | Action::Split { date, .. }
        | Action::CapitalGain { date, .. } => (false, *date),
        _ => (true, chrono::NaiveDate::MAX),
    }
}

fn event_currency(
    code: Option<&str>,
    default_currency: Option<&ResolvedCurrencyUnit>,
) -> Option<ResolvedCurrencyUnit> {
    match code.map(str::trim).filter(|code| !code.is_empty()) {
        Some(code) => ResolvedCurrencyUnit::from_code(code),
        None => default_currency.cloned(),
    }
}

fn event_timestamp(key: &str, date: Option<i64>) -> Option<i64> {
    key.parse::<i64>().ok().or(date)
}

fn normalize_split_event(split: &crate::history::wire::SplitEvent) -> Option<SplitRatio> {
    if let (Some(numerator), Some(denominator)) = (split.numerator, split.denominator)
        && let Some(pair) = normalize_split_pair(numerator, denominator)
    {
        return Some(pair);
    }

    split.split_ratio.as_deref().and_then(normalize_split_ratio)
}

fn normalize_split_ratio(ratio: &str) -> Option<SplitRatio> {
    let ratio = ratio.trim();
    for separator in ['/', ':'] {
        if let Some((numerator, denominator)) = ratio.split_once(separator) {
            return normalize_split_pair(
                parse_split_component(numerator)?,
                parse_split_component(denominator)?,
            );
        }
    }

    normalize_split_pair(parse_split_component(ratio)?, Decimal::ONE)
}

fn parse_split_component(value: &str) -> Option<Decimal> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    value
        .parse::<Decimal>()
        .or_else(|_| Decimal::from_scientific(value))
        .ok()
}

fn normalize_split_pair(numerator: Decimal, denominator: Decimal) -> Option<SplitRatio> {
    let (numerator, numerator_scale) = split_component_parts(numerator)?;
    let (denominator, denominator_scale) = split_component_parts(denominator)?;
    let scale = numerator_scale.max(denominator_scale);

    let numerator = numerator.checked_mul(pow10(scale - numerator_scale)?)?;
    let denominator = denominator.checked_mul(pow10(scale - denominator_scale)?)?;

    let gcd = gcd(numerator, denominator);
    let numerator = numerator / gcd;
    let denominator = denominator / gcd;

    Some(SplitRatio::new(
        NonZeroU32::new(u32::try_from(numerator).ok()?)?,
        NonZeroU32::new(u32::try_from(denominator).ok()?)?,
    ))
}

fn split_component_parts(value: Decimal) -> Option<(u128, u32)> {
    let value = value.normalize();
    let mantissa = value.mantissa();
    if mantissa <= 0 {
        return None;
    }
    Some((u128::try_from(mantissa).ok()?, value.scale()))
}

const fn pow10(exponent: u32) -> Option<u128> {
    10_u128.checked_pow(exponent)
}

const fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}
