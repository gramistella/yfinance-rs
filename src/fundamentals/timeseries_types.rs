//! The timeseries types the statements request.
//!
//! Since Yahoo moved its statements to Morningstar, every field comes from a Morningstar data
//! ID. A data ID names the same figure in every statement, so a statement can request an ID
//! that Yahoo's Financials page shows on another statement.

use super::StatementPeriod;

/// One timeseries type, without its period: a Morningstar data ID, requested as
/// `<id>_<12M|3M|TTM>`, for example `EQT07_12M`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TimeseriesType(&'static str);

impl TimeseriesType {
    /// The type name to request, which is also its key in the response.
    pub(super) fn name(self, period: StatementPeriod) -> String {
        format!("{}_{}", self.0, period.data_id_suffix())
    }
}

/// Income statement types, named after their Morningstar key.
pub(super) mod income {
    use super::TimeseriesType;

    /// `TotalRevenue`.
    pub(in crate::fundamentals) const TOTAL_REVENUE: TimeseriesType = TimeseriesType("EQT07");
    /// `CostOfRevenue`, negative as Yahoo sends it.
    pub(in crate::fundamentals) const COST_OF_REVENUE: TimeseriesType = TimeseriesType("EQ8Y4");
    /// `GrossProfit`.
    pub(in crate::fundamentals) const GROSS_PROFIT: TimeseriesType = TimeseriesType("EQ46Q");
    /// `TotalOperatingProfitLoss`.
    pub(in crate::fundamentals) const OPERATING_INCOME: TimeseriesType = TimeseriesType("EQIEA");
    /// `EBIT`.
    pub(in crate::fundamentals) const EBIT: TimeseriesType = TimeseriesType("EQQWX");
    /// `NetIncomeAfterNonControllingMinorityInterests`.
    pub(in crate::fundamentals) const NET_INCOME: TimeseriesType = TimeseriesType("EQ7WE");
    /// `NetIncomeFromContinuingOperations`.
    pub(in crate::fundamentals) const NET_INCOME_FROM_CONTINUING_OPERATIONS: TimeseriesType =
        TimeseriesType("EQVHZ");
    /// `NormalizedIncome`, which Morningstar defines differently from Yahoo's old type.
    pub(in crate::fundamentals) const NORMALIZED_INCOME: TimeseriesType = TimeseriesType("EQHQA");
    /// `TotalUnusualItems`, positive for a one-off cost and negative for a one-off gain.
    pub(in crate::fundamentals) const TOTAL_UNUSUAL_ITEMS: TimeseriesType = TimeseriesType("EQAKX");
    /// `TaxEffectOfUnusualItems`.
    pub(in crate::fundamentals) const TAX_EFFECT_OF_UNUSUAL_ITEMS: TimeseriesType =
        TimeseriesType("EQNHK");
    /// `InterestExpenseNetOfCapitalizedInterest`, negative as Yahoo sends it. Banks have no
    /// rows.
    pub(in crate::fundamentals) const INTEREST_EXPENSE: TimeseriesType = TimeseriesType("EQC28");
    /// `ProvisionForIncomeTax`, negative for a tax expense as Yahoo sends it.
    pub(in crate::fundamentals) const TAX_PROVISION: TimeseriesType = TimeseriesType("EQYDI");
    /// `DepreciationAndAmortizationNonCashAdjustment`, the cash flow statement's add-back, so
    /// positive as Yahoo sends it.
    pub(in crate::fundamentals) const DEPRECIATION_AND_AMORTIZATION: TimeseriesType =
        TimeseriesType("EQ41Y");
    /// `StockBasedCompensationNonCashAdjustment`, the cash flow statement's add-back.
    pub(in crate::fundamentals) const STOCK_BASED_COMPENSATION: TimeseriesType =
        TimeseriesType("EQ2LG");
    /// `TaxRateCalculated`, a ratio.
    pub(in crate::fundamentals) const TAX_RATE: TimeseriesType = TimeseriesType("EQ4ZG");
    /// `DilutedWeightedAverageSharesOutstanding`, a share count.
    pub(in crate::fundamentals) const DILUTED_AVERAGE_SHARES: TimeseriesType =
        TimeseriesType("EQAFC");

    pub(in crate::fundamentals) const MONETARY: [TimeseriesType; 14] = [
        TOTAL_REVENUE,
        COST_OF_REVENUE,
        GROSS_PROFIT,
        OPERATING_INCOME,
        EBIT,
        NET_INCOME,
        NET_INCOME_FROM_CONTINUING_OPERATIONS,
        NORMALIZED_INCOME,
        TOTAL_UNUSUAL_ITEMS,
        TAX_EFFECT_OF_UNUSUAL_ITEMS,
        INTEREST_EXPENSE,
        TAX_PROVISION,
        DEPRECIATION_AND_AMORTIZATION,
        STOCK_BASED_COMPENSATION,
    ];
}

/// Balance sheet types, named after their Morningstar key.
pub(super) mod balance {
    use super::TimeseriesType;

    /// `TotalAssets`.
    pub(in crate::fundamentals) const TOTAL_ASSETS: TimeseriesType = TimeseriesType("EQYZU");
    /// `TotalLiabilities`.
    pub(in crate::fundamentals) const TOTAL_LIABILITIES: TimeseriesType = TimeseriesType("EQRG7");
    /// `EquityAttributableToParentStockholders`.
    pub(in crate::fundamentals) const STOCKHOLDERS_EQUITY: TimeseriesType = TimeseriesType("EQTCA");
    /// `CashAndCashEquivalents`, which includes restricted cash.
    pub(in crate::fundamentals) const CASH: TimeseriesType = TimeseriesType("EQWXW");
    /// `LongTermDebt`.
    pub(in crate::fundamentals) const LONG_TERM_DEBT: TimeseriesType = TimeseriesType("EQW4W");
    /// `CurrentDebt`.
    pub(in crate::fundamentals) const CURRENT_DEBT: TimeseriesType = TimeseriesType("EQJGY");
    /// `DebtAndCapitalLeaseObligations`, the total debt of banks without their customer
    /// deposits.
    pub(in crate::fundamentals) const DEBT_AND_CAPITAL_LEASE_OBLIGATIONS: TimeseriesType =
        TimeseriesType("EQIPG");
    /// `TotalDebt`, which for banks includes customer deposits.
    pub(in crate::fundamentals) const TOTAL_DEBT: TimeseriesType = TimeseriesType("EQRIO");
    /// `CashCashEquivalentsAndShortTermInvestments`.
    pub(in crate::fundamentals) const CASH_AND_SHORT_TERM_INVESTMENTS: TimeseriesType =
        TimeseriesType("EQCAM");
    /// `CommonSharesOutstanding`, a share count. Morningstar's `OrdinarySharesNumber` is shares
    /// issued, not outstanding.
    pub(in crate::fundamentals) const COMMON_SHARES_OUTSTANDING: TimeseriesType =
        TimeseriesType("EQIZJ");
    /// `TotalCurrentAssets`.
    pub(in crate::fundamentals) const CURRENT_ASSETS: TimeseriesType = TimeseriesType("EQGNO");
    /// `TotalCurrentLiabilities`.
    pub(in crate::fundamentals) const CURRENT_LIABILITIES: TimeseriesType = TimeseriesType("EQVQ9");
    /// `TradeAccountsReceivableCurrent`, the receivables of most companies.
    pub(in crate::fundamentals) const TRADE_ACCOUNTS_RECEIVABLE_CURRENT: TimeseriesType =
        TimeseriesType("EQHUP");
    /// `TradeAccountsReceivable`, the receivables of banks, which have no current split.
    pub(in crate::fundamentals) const TRADE_ACCOUNTS_RECEIVABLE: TimeseriesType =
        TimeseriesType("EQ7Y2");
    /// `Inventories`.
    pub(in crate::fundamentals) const INVENTORY: TimeseriesType = TimeseriesType("EQF4K");
    /// `TradeAccountsPayableCurrent`.
    pub(in crate::fundamentals) const ACCOUNTS_PAYABLE: TimeseriesType = TimeseriesType("EQNFD");
    /// `NetPropertyPlantAndEquipment`.
    pub(in crate::fundamentals) const NET_PPE: TimeseriesType = TimeseriesType("EQ4VM");
    /// `Goodwill`.
    pub(in crate::fundamentals) const GOODWILL: TimeseriesType = TimeseriesType("EQBSX");
    /// `OtherIntangibleAssets`.
    pub(in crate::fundamentals) const OTHER_INTANGIBLE_ASSETS: TimeseriesType =
        TimeseriesType("EQ01L");

    pub(in crate::fundamentals) const MONETARY: [TimeseriesType; 18] = [
        TOTAL_ASSETS,
        TOTAL_LIABILITIES,
        STOCKHOLDERS_EQUITY,
        CASH,
        LONG_TERM_DEBT,
        CURRENT_DEBT,
        DEBT_AND_CAPITAL_LEASE_OBLIGATIONS,
        TOTAL_DEBT,
        CASH_AND_SHORT_TERM_INVESTMENTS,
        CURRENT_ASSETS,
        CURRENT_LIABILITIES,
        TRADE_ACCOUNTS_RECEIVABLE_CURRENT,
        TRADE_ACCOUNTS_RECEIVABLE,
        INVENTORY,
        ACCOUNTS_PAYABLE,
        NET_PPE,
        GOODWILL,
        OTHER_INTANGIBLE_ASSETS,
    ];
}

/// Cash flow statement types, named after their Morningstar key.
pub(super) mod cashflow {
    use super::TimeseriesType;

    /// `CashFlowFromOperatingActivitiesIndirect`.
    pub(in crate::fundamentals) const OPERATING_CASH_FLOW: TimeseriesType = TimeseriesType("EQ9RO");
    /// `CapitalExpenditureCalculated`, which Morningstar sends as a positive amount spent.
    pub(in crate::fundamentals) const CAPITAL_EXPENDITURE_CALCULATED: TimeseriesType =
        TimeseriesType("EQUZ0");
    /// `NetIncomeAfterNonControllingMinorityInterests`, the income statement's net income.
    /// The cash flow statement's own `IncomeLossBeforeNonCashAdjustment` differs from the old
    /// cash flow net income for many companies.
    pub(in crate::fundamentals) const NET_INCOME: TimeseriesType = TimeseriesType("EQ7WE");
    /// `DepreciationAndAmortizationNonCashAdjustment`.
    pub(in crate::fundamentals) const DEPRECIATION_AND_AMORTIZATION: TimeseriesType =
        TimeseriesType("EQ41Y");
    /// `CashDividendsPaid`.
    pub(in crate::fundamentals) const CASH_DIVIDENDS_PAID: TimeseriesType = TimeseriesType("EQQUA");
    /// `StockBasedCompensationNonCashAdjustment`.
    pub(in crate::fundamentals) const STOCK_BASED_COMPENSATION: TimeseriesType =
        TimeseriesType("EQ2LG");
    /// `RepurchaseOfCapitalStock`.
    pub(in crate::fundamentals) const REPURCHASE_OF_CAPITAL_STOCK: TimeseriesType =
        TimeseriesType("EQB2X");
    /// `ChangesInOperatingCapital`.
    pub(in crate::fundamentals) const CHANGE_IN_WORKING_CAPITAL: TimeseriesType =
        TimeseriesType("EQXNQ");

    pub(in crate::fundamentals) const MONETARY: [TimeseriesType; 8] = [
        OPERATING_CASH_FLOW,
        CAPITAL_EXPENDITURE_CALCULATED,
        NET_INCOME,
        DEPRECIATION_AND_AMORTIZATION,
        CASH_DIVIDENDS_PAID,
        STOCK_BASED_COMPENSATION,
        REPURCHASE_OF_CAPITAL_STOCK,
        CHANGE_IN_WORKING_CAPITAL,
    ];
}
