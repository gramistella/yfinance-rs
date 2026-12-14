use crate::core::client::{CacheMode, RetryConfig};

/// Per-call behavior shared by builders and internal fetch helpers.
#[derive(Clone, Debug)]
pub struct CallOptions {
    pub(crate) cache_mode: CacheMode,
    retry_override: Option<RetryConfig>,
}

impl CallOptions {
    pub(crate) const fn new() -> Self {
        Self {
            cache_mode: CacheMode::Default,
            retry_override: None,
        }
    }

    pub(crate) const fn cache_mode(&self) -> CacheMode {
        self.cache_mode
    }

    pub(crate) const fn retry_override(&self) -> Option<&RetryConfig> {
        self.retry_override.as_ref()
    }

    pub(crate) const fn with_cache_mode(mut self, mode: CacheMode) -> Self {
        self.cache_mode = mode;
        self
    }

    pub(crate) fn with_retry_policy(mut self, cfg: Option<RetryConfig>) -> Self {
        self.retry_override = cfg;
        self
    }
}

impl Default for CallOptions {
    fn default() -> Self {
        Self::new()
    }
}

macro_rules! impl_call_option_setters {
    () => {
        /// Sets the cache mode for this request.
        #[must_use]
        pub const fn cache_mode(mut self, mode: $crate::core::CacheMode) -> Self {
            self.options.cache_mode = mode;
            self
        }

        /// Overrides the retry policy for this request.
        #[must_use]
        pub fn retry_policy(mut self, cfg: Option<$crate::core::RetryConfig>) -> Self {
            self.options = self.options.with_retry_policy(cfg);
            self
        }
    };
}

pub(crate) use impl_call_option_setters;
