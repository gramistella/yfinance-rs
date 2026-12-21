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
    /// `NetIncomeAfterExtraordinaryItemsAndDiscontinuedOperations`: net income before minority
    /// interests are subtracted.
    pub(in crate::fundamentals) const NET_INCOME_INCLUDING_NONCONTROLLING_INTERESTS:
        TimeseriesType = TimeseriesType("EQGH5");
    /// `NetIncomeAvailableToCommonStockholders`: net income after minority interests and
    /// preferred and other distributions.
    pub(in crate::fundamentals) const NET_INCOME_COMMON_STOCKHOLDERS: TimeseriesType =
        TimeseriesType("EQUVT");
    /// `NormalizedIncome`, which Morningstar defines differently from Yahoo's old type.
    pub(in crate::fundamentals) const NORMALIZED_INCOME: TimeseriesType = TimeseriesType("EQHQA");
    /// `TotalUnusualItems`, positive for a one-off cost and negative for a one-off gain.
    pub(in crate::fundamentals) const TOTAL_UNUSUAL_ITEMS: TimeseriesType = TimeseriesType("EQAKX");
    /// `TaxEffectOfUnusualItems`.
    pub(in crate::fundamentals) const TAX_EFFECT_OF_UNUSUAL_ITEMS: TimeseriesType =
        TimeseriesType("EQNHK");
    /// `IrregularIncomeExpenses`, a gain positive and an expense negative as Yahoo sends it.
    pub(in crate::fundamentals) const IRREGULAR_INCOME_EXPENSES: TimeseriesType =
        TimeseriesType("EQO2Y");
    /// `NetInvestmentIncome`, income positive. Its children are `DividendAndInvestmentIncome`
    /// and, in template N, `IncomeFromAssociatesJointVenturesAndOtherParticipatingInterests`.
    pub(in crate::fundamentals) const NET_INVESTMENT_INCOME: TimeseriesType =
        TimeseriesType("EQYSV");
    /// `DividendAndInvestmentIncome`, income positive, a child of `NetInvestmentIncome`.
    pub(in crate::fundamentals) const DIVIDEND_AND_INVESTMENT_INCOME: TimeseriesType =
        TimeseriesType("EQF0Z");
    /// `IncomeFromAssociatesJointVenturesAndOtherParticipatingInterests`, income positive. A
    /// child of `NetInvestmentIncome` in template N and a top-level line in templates B and I.
    pub(in crate::fundamentals) const INCOME_FROM_ASSOCIATES_AND_JOINT_VENTURES: TimeseriesType =
        TimeseriesType("EQZU4");
    /// `InterestExpenseNetOfCapitalizedInterest`, negative as Yahoo sends it. Banks have no
    /// rows.
    pub(in crate::fundamentals) const INTEREST_EXPENSE: TimeseriesType = TimeseriesType("EQC28");
    /// `InterestExpenseCostOfRevenue`, the interest expense of banks, negative as Yahoo sends
    /// it.
    pub(in crate::fundamentals) const INTEREST_EXPENSE_COST_OF_REVENUE: TimeseriesType =
        TimeseriesType("EQDM0");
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
    /// `ResearchAndDevelopmentExpenses`, negative as Yahoo sends it.
    pub(in crate::fundamentals) const RESEARCH_AND_DEVELOPMENT: TimeseriesType =
        TimeseriesType("EQWH1");
    /// `SellingGeneralAndAdministrativeExpenses`, negative as Yahoo sends it. For banks it is
    /// a broader non-interest expense.
    pub(in crate::fundamentals) const SELLING_GENERAL_AND_ADMINISTRATIVE: TimeseriesType =
        TimeseriesType("EQYWG");
    /// `InterestIncome`. Banks have no rows.
    pub(in crate::fundamentals) const INTEREST_INCOME: TimeseriesType = TimeseriesType("EQTCY");
    /// `NetInterestIncome`. Only banks have rows.
    pub(in crate::fundamentals) const NET_INTEREST_INCOME: TimeseriesType = TimeseriesType("EQFK8");
    /// `DilutedWeightedAverageSharesOutstanding`, a share count.
    pub(in crate::fundamentals) const DILUTED_AVERAGE_SHARES: TimeseriesType =
        TimeseriesType("EQAFC");

    pub(in crate::fundamentals) const MONETARY: [TimeseriesType; 25] = [
        TOTAL_REVENUE,
        COST_OF_REVENUE,
        GROSS_PROFIT,
        OPERATING_INCOME,
        EBIT,
        NET_INCOME,
        NET_INCOME_FROM_CONTINUING_OPERATIONS,
        NET_INCOME_INCLUDING_NONCONTROLLING_INTERESTS,
        NET_INCOME_COMMON_STOCKHOLDERS,
        NORMALIZED_INCOME,
        TOTAL_UNUSUAL_ITEMS,
        TAX_EFFECT_OF_UNUSUAL_ITEMS,
        IRREGULAR_INCOME_EXPENSES,
        NET_INVESTMENT_INCOME,
        DIVIDEND_AND_INVESTMENT_INCOME,
        INCOME_FROM_ASSOCIATES_AND_JOINT_VENTURES,
        INTEREST_EXPENSE,
        INTEREST_EXPENSE_COST_OF_REVENUE,
        TAX_PROVISION,
        DEPRECIATION_AND_AMORTIZATION,
        STOCK_BASED_COMPENSATION,
        RESEARCH_AND_DEVELOPMENT,
        SELLING_GENERAL_AND_ADMINISTRATIVE,
        INTEREST_INCOME,
        NET_INTEREST_INCOME,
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
    /// `CommonEquityBookValue`: stockholders' equity less preferred stock.
    pub(in crate::fundamentals) const COMMON_STOCK_EQUITY: TimeseriesType = TimeseriesType("EQ1HC");
    /// `NonControllingMinorityInterests`. Companies without minority interests have no rows.
    pub(in crate::fundamentals) const MINORITY_INTEREST: TimeseriesType = TimeseriesType("EQVX1");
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
    /// `CommonSharesTreasury`, a share count.
    pub(in crate::fundamentals) const COMMON_SHARES_TREASURY: TimeseriesType =
        TimeseriesType("EQYA3");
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

    /// `RetainedEarnings`, which Yahoo's balance sheet template lists as
    /// `RetainedEarningsAccumulatedDeficit`.
    pub(in crate::fundamentals) const RETAINED_EARNINGS: TimeseriesType = TimeseriesType("EQ20R");
    /// `WorkingCapital`.
    pub(in crate::fundamentals) const WORKING_CAPITAL: TimeseriesType = TimeseriesType("EQZSD");
    /// `TangibleBookValue`, which for banks includes preferred stock.
    pub(in crate::fundamentals) const TANGIBLE_BOOK_VALUE: TimeseriesType = TimeseriesType("EQDS8");
    /// `InvestedCapital`: total equity plus `TotalDebt`, so customer deposits for banks.
    pub(in crate::fundamentals) const INVESTED_CAPITAL: TimeseriesType = TimeseriesType("EQ4YW");

    pub(in crate::fundamentals) const MONETARY: [TimeseriesType; 24] = [
        TOTAL_ASSETS,
        TOTAL_LIABILITIES,
        STOCKHOLDERS_EQUITY,
        COMMON_STOCK_EQUITY,
        MINORITY_INTEREST,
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
        RETAINED_EARNINGS,
        WORKING_CAPITAL,
        TANGIBLE_BOOK_VALUE,
        INVESTED_CAPITAL,
    ];

    /// The share counts, which aren't money.
    pub(in crate::fundamentals) const SHARE_COUNTS: [TimeseriesType; 2] =
        [COMMON_SHARES_OUTSTANDING, COMMON_SHARES_TREASURY];

    /// `DebtDueInYear1` … `DebtDueInYear5`, `DebtDueBeyond` and `DebtMaturityScheduleTotal`,
    /// in the order of `MaturitySchedule`'s fields.
    pub(in crate::fundamentals) const DEBT_MATURITIES: [TimeseriesType; 7] = [
        TimeseriesType("EQGV8"),
        TimeseriesType("EQ5MV"),
        TimeseriesType("EQOUC"),
        TimeseriesType("EQDDR"),
        TimeseriesType("EQHP2"),
        TimeseriesType("EQH7L"),
        TimeseriesType("EQMWL"),
    ];

    /// `OperatingLeaseDueInYear1` … `OperatingLeaseDueInYear5`, `OperatingLeaseDueBeyond` and
    /// `OperatingLeaseObligationMaturityScheduleTotal`, in the order of `MaturitySchedule`'s
    /// fields.
    pub(in crate::fundamentals) const OPERATING_LEASE_MATURITIES: [TimeseriesType; 7] = [
        TimeseriesType("EQ253"),
        TimeseriesType("EQ7H7"),
        TimeseriesType("EQA37"),
        TimeseriesType("EQ15C"),
        TimeseriesType("EQ07R"),
        TimeseriesType("EQ5WT"),
        TimeseriesType("EQH7Q"),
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
    /// `PurchaseAcquisitionOfBusiness`, negative for cash spent as Yahoo sends it. Its parent
    /// `PurchaseSaleOfBusinessNet` (EQL9Z) nets in sales of businesses.
    pub(in crate::fundamentals) const PURCHASE_OF_BUSINESS: TimeseriesType =
        TimeseriesType("EQJ61");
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
    /// `NetInvestmentIncomeLossNonCashAdjustment`, a gain negative because it is reversed out of
    /// operating cash flow, as Yahoo sends it.
    pub(in crate::fundamentals) const NET_INVESTMENT_INCOME_ADJUSTMENT: TimeseriesType =
        TimeseriesType("EQDIO");
    /// `DividendAndInterestIncomeNonCashAdjustment`, a child of `NetInvestmentIncome...`
    /// (EQDIO).
    pub(in crate::fundamentals) const DIVIDEND_AND_INTEREST_INCOME_ADJUSTMENT: TimeseriesType =
        TimeseriesType("EQKUL");
    /// `ShareOfProfitLossFromAssociatesJointVenturesAndOtherEquityInvestmentsNonCashAdjustment`,
    /// a child of EQDIO.
    pub(in crate::fundamentals) const ASSOCIATES_AND_JOINT_VENTURES_ADJUSTMENT: TimeseriesType =
        TimeseriesType("EQNTP");
    /// `NetForeignExchangeGainLossNonCashAdjustment`, a child of EQDIO.
    pub(in crate::fundamentals) const FOREIGN_EXCHANGE_GAIN_LOSS_ADJUSTMENT: TimeseriesType =
        TimeseriesType("EQ7WB");

    /// `IncomeTaxPaidSupplemental`, negative for tax paid as Yahoo sends it.
    pub(in crate::fundamentals) const INCOME_TAXES_PAID: TimeseriesType = TimeseriesType("EQ2GM");
    /// `ReportedDilutedAdjustedFundsFromOperations`, a REIT's diluted AFFO, a total.
    pub(in crate::fundamentals) const DILUTED_AFFO: TimeseriesType = TimeseriesType("EQX6C");
    /// `ReportedDilutedAdjustedFundsFromOperationsPerShare`, a per-share amount.
    pub(in crate::fundamentals) const DILUTED_AFFO_PER_SHARE: TimeseriesType =
        TimeseriesType("EQR84");

    pub(in crate::fundamentals) const MONETARY: [TimeseriesType; 15] = [
        OPERATING_CASH_FLOW,
        CAPITAL_EXPENDITURE_CALCULATED,
        PURCHASE_OF_BUSINESS,
        NET_INCOME,
        DEPRECIATION_AND_AMORTIZATION,
        CASH_DIVIDENDS_PAID,
        STOCK_BASED_COMPENSATION,
        REPURCHASE_OF_CAPITAL_STOCK,
        CHANGE_IN_WORKING_CAPITAL,
        NET_INVESTMENT_INCOME_ADJUSTMENT,
        DIVIDEND_AND_INTEREST_INCOME_ADJUSTMENT,
        ASSOCIATES_AND_JOINT_VENTURES_ADJUSTMENT,
        FOREIGN_EXCHANGE_GAIN_LOSS_ADJUSTMENT,
        INCOME_TAXES_PAID,
        DILUTED_AFFO,
    ];
}
