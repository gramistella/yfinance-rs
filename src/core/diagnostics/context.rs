use crate::core::{ProjectionIssue, YfDiagnostics, YfError, YfResponse, YfWarning};

#[derive(Debug, Clone)]
pub struct ProjectionContext {
    endpoint: &'static str,
    diagnostics: YfDiagnostics,
}

impl ProjectionContext {
    pub(crate) const fn new(endpoint: &'static str) -> Self {
        Self {
            endpoint,
            diagnostics: YfDiagnostics::new(),
        }
    }

    pub(crate) fn record(&mut self, warning: YfWarning) -> Result<(), YfError> {
        self.diagnostics.push(warning);
        Ok(())
    }

    pub(crate) fn dropped_item(
        &mut self,
        item: &'static str,
        key: Option<&str>,
        reason: ProjectionIssue,
    ) -> Result<(), YfError> {
        self.record(YfWarning::DroppedItem {
            endpoint: self.endpoint,
            item,
            key: key.map(str::to_owned),
            reason,
        })
    }

    pub(crate) fn omitted_present_field(
        &mut self,
        path: &'static str,
        key: Option<&str>,
        reason: ProjectionIssue,
    ) -> Result<(), YfError> {
        self.record(YfWarning::OmittedPresentField {
            endpoint: self.endpoint,
            path,
            key: key.map(str::to_owned),
            reason,
        })
    }

    pub(crate) fn provider_feature_unavailable(
        &mut self,
        feature: &'static str,
        reason: ProjectionIssue,
    ) -> Result<(), YfError> {
        self.record(YfWarning::ProviderFeatureUnavailable {
            endpoint: self.endpoint,
            feature,
            reason,
        })
    }

    pub(crate) fn unavailable_feature(&mut self, feature: &'static str) -> Result<(), YfError> {
        self.provider_feature_unavailable(feature, ProjectionIssue::ProviderUnavailable { feature })
    }

    pub(crate) fn extend(&mut self, diagnostics: YfDiagnostics) {
        self.diagnostics.extend(diagnostics);
    }

    pub(crate) fn finish<T>(self, data: T) -> YfResponse<T> {
        YfResponse::new(data, self.diagnostics)
    }
}
