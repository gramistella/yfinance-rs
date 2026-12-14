use crate::core::{
    ProjectionContext, ProjectionIssue, YfError, conversions::decimal_from_f64,
    diagnostics::optional_projected,
};
use paft::Decimal;

pub fn optional_decimal_f64(
    ctx: &mut ProjectionContext,
    path: &'static str,
    key: Option<&str>,
    value: Option<f64>,
    target: &'static str,
) -> Result<Option<Decimal>, YfError> {
    optional_projected(ctx, path, key, value, |value| {
        decimal_from_f64(value).ok_or(ProjectionIssue::ConversionFailed { target })
    })
}
