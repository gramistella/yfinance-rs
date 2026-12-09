//! The timeseries types the statements request.
//!
//! Since Yahoo moved its statements to Morningstar, most fields come from Morningstar data
//! IDs. The rest still come from Yahoo's original types, which return their old values for
//! now. Both kinds of type can share one request for the same period kind.

use super::StatementPeriod;

/// One timeseries type, without its period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TimeseriesType {
    /// One of Yahoo's original types, requested as `<annual|quarterly|trailing><name>`, for
    /// example `annualEBIT`.
    Legacy(&'static str),
    /// A Morningstar data ID, requested as `<id>_<12M|3M|TTM>`, for example `EQT07_12M`.
    DataId(&'static str),
}

impl TimeseriesType {
    /// The type name to request, which is also its key in the response.
    pub(super) fn name(self, period: StatementPeriod) -> String {
        match self {
            Self::Legacy(name) => format!("{}{name}", period.prefix()),
            Self::DataId(id) => format!("{id}_{}", period.data_id_suffix()),
        }
    }
}

/// Income statement types. Data IDs are named after their Morningstar key.
pub(super) mod income {
    use super::TimeseriesType;
    use super::TimeseriesType::{DataId, Legacy};

    /// `TotalRevenue`.
    pub(in crate::fundamentals) const TOTAL_REVENUE: TimeseriesType = DataId("EQT07");
    /// `CostOfRevenue`, negative as Yahoo sends it.
    pub(in crate::fundamentals) const COST_OF_REVENUE: TimeseriesType = DataId("EQ8Y4");
    /// `GrossProfit`.
    pub(in crate::fundamentals) const GROSS_PROFIT: TimeseriesType = DataId("EQ46Q");
    /// `TotalOperatingProfitLoss`.
    pub(in crate::fundamentals) const OPERATING_INCOME: TimeseriesType = DataId("EQIEA");
    pub(in crate::fundamentals) const EBIT: TimeseriesType = Legacy("EBIT");
    /// `NetIncomeAfterNonControllingMinorityInterests`.
    pub(in crate::fundamentals) const NET_INCOME: TimeseriesType = DataId("EQ7WE");
    pub(in crate::fundamentals) const NET_INCOME_FROM_CONTINUING_OPERATIONS: TimeseriesType =
        Legacy("NetIncomeFromContinuingOperations");
    /// `NormalizedIncome`, which Morningstar defines differently from Yahoo's old type.
    pub(in crate::fundamentals) const NORMALIZED_INCOME: TimeseriesType = DataId("EQHQA");
    /// `InterestExpenseNetOfCapitalizedInterest`, negative as Yahoo sends it. Banks have no
    /// rows.
    pub(in crate::fundamentals) const INTEREST_EXPENSE: TimeseriesType = DataId("EQC28");
    /// `ProvisionForIncomeTax`, negative for a tax expense as Yahoo sends it.
    pub(in crate::fundamentals) const TAX_PROVISION: TimeseriesType = DataId("EQYDI");
    pub(in crate::fundamentals) const DEPRECIATION_AND_AMORTIZATION: TimeseriesType =
        Legacy("DepreciationAndAmortization");
    /// `DilutedWeightedAverageSharesOutstanding`, a share count.
    pub(in crate::fundamentals) const DILUTED_AVERAGE_SHARES: TimeseriesType = DataId("EQAFC");

    pub(in crate::fundamentals) const MONETARY: [TimeseriesType; 11] = [
        TOTAL_REVENUE,
        COST_OF_REVENUE,
        GROSS_PROFIT,
        OPERATING_INCOME,
        EBIT,
        NET_INCOME,
        NET_INCOME_FROM_CONTINUING_OPERATIONS,
        NORMALIZED_INCOME,
        INTEREST_EXPENSE,
        TAX_PROVISION,
        DEPRECIATION_AND_AMORTIZATION,
    ];
}

/// Balance sheet types. Data IDs are named after their Morningstar key.
pub(super) mod balance {
    use super::TimeseriesType;
    use super::TimeseriesType::DataId;

    /// `TotalAssets`.
    pub(in crate::fundamentals) const TOTAL_ASSETS: TimeseriesType = DataId("EQYZU");
    /// `TotalLiabilities`.
    pub(in crate::fundamentals) const TOTAL_LIABILITIES: TimeseriesType = DataId("EQRG7");
    /// `EquityAttributableToParentStockholders`.
    pub(in crate::fundamentals) const STOCKHOLDERS_EQUITY: TimeseriesType = DataId("EQTCA");
    /// `CashAndCashEquivalents`, which includes restricted cash.
    pub(in crate::fundamentals) const CASH: TimeseriesType = DataId("EQWXW");
    /// `LongTermDebt`.
    pub(in crate::fundamentals) const LONG_TERM_DEBT: TimeseriesType = DataId("EQW4W");
    /// `CurrentDebt`.
    pub(in crate::fundamentals) const CURRENT_DEBT: TimeseriesType = DataId("EQJGY");
    /// `DebtAndCapitalLeaseObligations`, the total debt of banks without their customer
    /// deposits.
    pub(in crate::fundamentals) const DEBT_AND_CAPITAL_LEASE_OBLIGATIONS: TimeseriesType =
        DataId("EQIPG");
    /// `TotalDebt`, which for banks includes customer deposits.
    pub(in crate::fundamentals) const TOTAL_DEBT: TimeseriesType = DataId("EQRIO");
    /// `CashCashEquivalentsAndShortTermInvestments`.
    pub(in crate::fundamentals) const CASH_AND_SHORT_TERM_INVESTMENTS: TimeseriesType =
        DataId("EQCAM");
    /// `CommonSharesOutstanding`, a share count. Morningstar's `OrdinarySharesNumber` is shares
    /// issued, not outstanding.
    pub(in crate::fundamentals) const COMMON_SHARES_OUTSTANDING: TimeseriesType = DataId("EQIZJ");
    /// `TotalCurrentAssets`.
    pub(in crate::fundamentals) const CURRENT_ASSETS: TimeseriesType = DataId("EQGNO");
    /// `TotalCurrentLiabilities`.
    pub(in crate::fundamentals) const CURRENT_LIABILITIES: TimeseriesType = DataId("EQVQ9");
    /// `TradeAccountsReceivableCurrent`, the receivables of most companies.
    pub(in crate::fundamentals) const TRADE_ACCOUNTS_RECEIVABLE_CURRENT: TimeseriesType =
        DataId("EQHUP");
    /// `TradeAccountsReceivable`, the receivables of banks, which have no current split.
    pub(in crate::fundamentals) const TRADE_ACCOUNTS_RECEIVABLE: TimeseriesType = DataId("EQ7Y2");
    /// `Inventories`.
    pub(in crate::fundamentals) const INVENTORY: TimeseriesType = DataId("EQF4K");
    /// `TradeAccountsPayableCurrent`.
    pub(in crate::fundamentals) const ACCOUNTS_PAYABLE: TimeseriesType = DataId("EQNFD");
    /// `NetPropertyPlantAndEquipment`.
    pub(in crate::fundamentals) const NET_PPE: TimeseriesType = DataId("EQ4VM");
    /// `Goodwill`.
    pub(in crate::fundamentals) const GOODWILL: TimeseriesType = DataId("EQBSX");
    /// `OtherIntangibleAssets`.
    pub(in crate::fundamentals) const OTHER_INTANGIBLE_ASSETS: TimeseriesType = DataId("EQ01L");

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

/// Cash flow statement types. Data IDs are named after their Morningstar key.
pub(super) mod cashflow {
    use super::TimeseriesType;
    use super::TimeseriesType::{DataId, Legacy};

    /// `CashFlowFromOperatingActivitiesIndirect`.
    pub(in crate::fundamentals) const OPERATING_CASH_FLOW: TimeseriesType = DataId("EQ9RO");
    /// `CapitalExpenditureCalculated`, which Morningstar sends as a positive amount spent.
    pub(in crate::fundamentals) const CAPITAL_EXPENDITURE_CALCULATED: TimeseriesType =
        DataId("EQUZ0");
    pub(in crate::fundamentals) const NET_INCOME: TimeseriesType = Legacy("NetIncome");
    /// `DepreciationAndAmortizationNonCashAdjustment`.
    pub(in crate::fundamentals) const DEPRECIATION_AND_AMORTIZATION: TimeseriesType =
        DataId("EQ41Y");
    /// `CashDividendsPaid`.
    pub(in crate::fundamentals) const CASH_DIVIDENDS_PAID: TimeseriesType = DataId("EQQUA");
    /// `StockBasedCompensationNonCashAdjustment`.
    pub(in crate::fundamentals) const STOCK_BASED_COMPENSATION: TimeseriesType = DataId("EQ2LG");
    /// `RepurchaseOfCapitalStock`.
    pub(in crate::fundamentals) const REPURCHASE_OF_CAPITAL_STOCK: TimeseriesType = DataId("EQB2X");
    /// `ChangesInOperatingCapital`.
    pub(in crate::fundamentals) const CHANGE_IN_WORKING_CAPITAL: TimeseriesType = DataId("EQXNQ");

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
