use std::fmt;

use super::ProjectionIssue;

/// A warning emitted by the Yahoo projection layer.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum YfWarning {
    /// A provider item was skipped because it could not form a valid public value.
    DroppedItem {
        /// Stable endpoint or mapper name.
        endpoint: &'static str,
        /// Stable item kind, such as `candle`, `dividend`, or `news_article`.
        item: &'static str,
        /// Provider key, timestamp, symbol, or row identifier when available.
        key: Option<String>,
        /// Why the item was dropped.
        reason: ProjectionIssue,
    },
    /// A provider field was present but omitted from an otherwise valid public item.
    OmittedPresentField {
        /// Stable endpoint or mapper name.
        endpoint: &'static str,
        /// Stable field path within the provider payload.
        path: &'static str,
        /// Provider key, timestamp, symbol, or row identifier when available.
        key: Option<String>,
        /// Why the field was omitted.
        reason: ProjectionIssue,
    },
    /// A requested provider module or feature was unavailable.
    ProviderFeatureUnavailable {
        /// Stable endpoint or mapper name.
        endpoint: &'static str,
        /// Feature or module name.
        feature: &'static str,
        /// Why the feature was unavailable.
        reason: ProjectionIssue,
    },
}

impl fmt::Display for YfWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DroppedItem {
                endpoint,
                item,
                key,
                reason,
            } => write!(
                f,
                "{endpoint}: dropped {item}{}: {reason}",
                fmt_key(key.as_deref())
            ),
            Self::OmittedPresentField {
                endpoint,
                path,
                key,
                reason,
            } => write!(
                f,
                "{endpoint}: omitted present field {path}{}: {reason}",
                fmt_key(key.as_deref())
            ),
            Self::ProviderFeatureUnavailable {
                endpoint,
                feature,
                reason,
            } => write!(
                f,
                "{endpoint}: provider feature {feature} unavailable: {reason}"
            ),
        }
    }
}

impl YfWarning {
    pub(crate) fn with_key_prefix(self, prefix: &str) -> Self {
        match self {
            Self::DroppedItem {
                endpoint,
                item,
                key,
                reason,
            } => Self::DroppedItem {
                endpoint,
                item,
                key: Some(prefixed_key(prefix, key)),
                reason,
            },
            Self::OmittedPresentField {
                endpoint,
                path,
                key,
                reason,
            } => Self::OmittedPresentField {
                endpoint,
                path,
                key: Some(prefixed_key(prefix, key)),
                reason,
            },
            other @ Self::ProviderFeatureUnavailable { .. } => other,
        }
    }
}

fn fmt_key(key: Option<&str>) -> String {
    key.map_or_else(String::new, |key| format!(" [{key}]"))
}

fn prefixed_key(prefix: &str, key: Option<String>) -> String {
    key.map_or_else(|| prefix.to_string(), |key| format!("{prefix}:{key}"))
}
