// Re-export types from paft without using prelude
pub use paft::fundamentals::analysis::{
    Earnings, EarningsQuarter, EarningsQuarterEps, EarningsYear,
};
pub use paft::fundamentals::profile::ShareCount;
pub use paft::fundamentals::statements::{
    BalanceSheetRow, Calendar, CashflowRow, IncomeStatementRow, MaturitySchedule,
};

/// One period's statement rows, each newest first.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FinancialStatementRows {
    /// The income statement rows.
    pub income_statement: Vec<IncomeStatementRow>,
    /// The balance sheet rows. Always empty for [`StatementPeriod::Ttm`](super::StatementPeriod::Ttm):
    /// Yahoo has no TTM balance sheet.
    pub balance_sheet: Vec<BalanceSheetRow>,
    /// The cash flow rows.
    pub cashflow: Vec<CashflowRow>,
}
