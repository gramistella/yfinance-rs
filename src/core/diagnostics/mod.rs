//! Diagnostics for Yahoo-to-`paft` projection.
//!
//! These types describe adapter-level data quality issues. They intentionally
//! live in `yfinance-rs`, not `paft`, because they describe whether Yahoo wire
//! data was projected losslessly into strict provider-agnostic models.

mod context;
mod issue;
mod monetary;
mod projection;
mod response;
mod warning;

pub(crate) use context::ProjectionContext;
pub use issue::ProjectionIssue;
pub(crate) use monetary::optional_decimal_f64;
pub(crate) use projection::{
    WireProjection, WireRaw, nonempty, nonempty_string, optional_projected, required_wire_value,
    wire_raw,
};
pub use response::{YfDiagnostics, YfResponse};
pub use warning::YfWarning;
