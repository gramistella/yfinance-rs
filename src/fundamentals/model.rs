// Re-export types from paft without using prelude
pub use paft::fundamentals::analysis::{
    Earnings, EarningsQuarter, EarningsQuarterEps, EarningsYear,
};
pub use paft::fundamentals::line_item::{
    AccountsPayable, AccountsReceivable, AssociatesAndJointVenturesAdjustment, BasicAverageShares,
    BasicEps, CapitalExpenditures, Cash, CashAndShortTermInvestments, CashDividendsPaid,
    ChangeInWorkingCapital, CommonStock, CommonStockEquity, CostOfRevenue, CurrentAssets,
    CurrentDebt, CurrentLiabilities, DebtMaturities, DepreciationAndAmortization,
    DilutedAdjustedFundsFromOperations, DilutedAdjustedFundsFromOperationsPerShare,
    DilutedAverageShares, DilutedEps, DividendAndInterestIncomeAdjustment,
    DividendAndInvestmentIncome, Ebit, Ebitda, EndCashPosition, FinancingCashflow,
    ForeignExchangeGainLossAdjustment, FreeCashFlow, Goodwill, GrossProfit,
    IncomeFromAssociatesAndJointVentures, IncomeTaxExpense, IncomeTaxesPaid, IntangibleAssets,
    InterestExpense, InterestIncome, Inventory, InvestedCapital, InvestingCashflow,
    IrregularIncomeExpenses, IssuanceOfDebt, LineItem, LongTermDebt, MinorityInterest, NetIncome,
    NetIncomeCommonStockholders, NetIncomeFromContinuingOperations,
    NetIncomeIncludingNoncontrollingInterests, NetInterestIncome, NetInvestmentIncome,
    NetInvestmentIncomeAdjustment, NetPropertyPlantEquipment, NormalizedNetIncome,
    OperatingCashflow, OperatingExpenses, OperatingIncome, OperatingLeaseMaturities,
    OptionLineItemExt, OtherCurrentAssets, OtherCurrentLiabilities, PretaxIncome,
    PurchaseOfBusiness, RepaymentOfDebt, RepurchaseOfCapitalStock, ResearchAndDevelopment,
    RetainedEarnings, SellingGeneralAndAdministrative, SharesOutstanding, StockBasedCompensation,
    TangibleBookValue, TaxEffectOfUnusualItems, TaxRate, TotalAssets, TotalDebt, TotalEquity,
    TotalLiabilities, TotalRevenue, TotalUnusualItems, TreasuryShares, TreasuryStock,
    WorkingCapital,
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
