mod api;
mod model;

mod fetch;
mod timeseries_types;
mod wire;

pub use model::{
    AccountsPayable, AccountsReceivable, AssociatesAndJointVenturesAdjustment, BalanceSheetRow,
    BasicAverageShares, BasicEps, Calendar, CapitalExpenditures, Cash, CashAndShortTermInvestments,
    CashDividendsPaid, CashflowRow, ChangeInWorkingCapital, CommonStock, CommonStockEquity,
    CostOfRevenue, CurrentAssets, CurrentDebt, CurrentLiabilities, DebtMaturities,
    DepreciationAndAmortization, DilutedAdjustedFundsFromOperations,
    DilutedAdjustedFundsFromOperationsPerShare, DilutedAverageShares, DilutedEps,
    DividendAndInterestIncomeAdjustment, DividendAndInvestmentIncome, Earnings, EarningsQuarter,
    EarningsQuarterEps, EarningsYear, Ebit, Ebitda, EndCashPosition, FinancialStatementRows,
    FinancingCashflow, ForeignExchangeGainLossAdjustment, FreeCashFlow, Goodwill, GrossProfit,
    IncomeFromAssociatesAndJointVentures, IncomeStatementRow, IncomeTaxExpense, IncomeTaxesPaid,
    IntangibleAssets, InterestExpense, InterestIncome, Inventory, InvestedCapital,
    InvestingCashflow, IrregularIncomeExpenses, IssuanceOfDebt, LineItem, LongTermDebt,
    MaturitySchedule, MinorityInterest, NetIncome, NetIncomeCommonStockholders,
    NetIncomeFromContinuingOperations, NetIncomeIncludingNoncontrollingInterests,
    NetInterestIncome, NetInvestmentIncome, NetInvestmentIncomeAdjustment,
    NetPropertyPlantEquipment, NormalizedNetIncome, OperatingCashflow, OperatingExpenses,
    OperatingIncome, OperatingLeaseMaturities, OptionLineItemExt, OtherCurrentAssets,
    OtherCurrentLiabilities, PretaxIncome, PurchaseOfBusiness, RepaymentOfDebt,
    RepurchaseOfCapitalStock, ResearchAndDevelopment, RetainedEarnings,
    SellingGeneralAndAdministrative, ShareCount, SharesOutstanding, StockBasedCompensation,
    TangibleBookValue, TaxEffectOfUnusualItems, TaxRate, TotalAssets, TotalDebt, TotalEquity,
    TotalLiabilities, TotalRevenue, TotalUnusualItems, TreasuryShares, TreasuryStock,
    WorkingCapital,
};

use crate::core::{CallOptions, YfClient, YfError};
use chrono::{DateTime, Utc};
use paft::money::Currency;

/// The reporting period of a statement timeseries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatementPeriod {
    /// Fiscal years.
    Annual,
    /// Fiscal quarters.
    Quarterly,
    /// Twelve months to the latest quarter, as computed by Yahoo.
    Ttm,
}

impl StatementPeriod {
    const fn from_quarterly(quarterly: bool) -> Self {
        if quarterly {
            Self::Quarterly
        } else {
            Self::Annual
        }
    }

    const fn prefix(self) -> &'static str {
        match self {
            Self::Annual => "annual",
            Self::Quarterly => "quarterly",
            Self::Ttm => "ttm",
        }
    }

    /// The period suffix of a Morningstar data ID type, as in `EQT07_12M`.
    const fn data_id_suffix(self) -> &'static str {
        match self {
            Self::Annual => "12M",
            Self::Quarterly => "3M",
            Self::Ttm => "TTM",
        }
    }
}

/// A builder for fetching fundamental financial data (statements, earnings, etc.).
pub struct FundamentalsBuilder {
    client: YfClient,
    symbol: String,
    options: CallOptions,
}

impl FundamentalsBuilder {
    /// Creates a new `FundamentalsBuilder` for a given symbol.
    pub fn new(client: &YfClient, symbol: impl Into<String>) -> Self {
        Self {
            client: client.clone(),
            symbol: symbol.into(),
            options: CallOptions::default(),
        }
    }

    crate::core::impl_call_option_setters!();

    /// Fetches a period's income statement, balance sheet and cash flow statement in one request.
    ///
    /// [`StatementPeriod::Ttm`] has no balance sheet, so its `balance_sheet` is empty.
    /// Provide `Some(currency)` to override the auto-resolved reporting currency for this call;
    /// pass `None` to enrich currency metadata from Yahoo and infer only when needed.
    ///
    /// # Errors
    ///
    /// Returns a `YfError` if the network request fails or the API response cannot be parsed.
    pub async fn financial_statements(
        &self,
        period: StatementPeriod,
        override_currency: Option<Currency>,
    ) -> Result<FinancialStatementRows, YfError> {
        api::financial_statements(
            &self.client,
            &self.symbol,
            period,
            override_currency,
            &self.options,
        )
        .await
    }

    /// Fetches earnings history and estimates.
    ///
    /// # Errors
    ///
    /// Returns a `YfError` if the network request fails or the API response cannot be parsed.
    pub async fn earnings(&self, override_currency: Option<Currency>) -> Result<Earnings, YfError> {
        api::earnings(&self.client, &self.symbol, override_currency, &self.options).await
    }

    /// Fetches corporate calendar events like earnings dates.
    ///
    /// # Errors
    ///
    /// Returns a `YfError` if the network request fails or the API response cannot be parsed.
    pub async fn calendar(&self) -> Result<Calendar, YfError> {
        api::calendar(&self.client, &self.symbol, &self.options).await
    }

    /// Fetches the historical number of shares outstanding.
    ///
    /// If `quarterly` is true, fetches quarterly data, otherwise annual data is fetched.
    /// The default request uses Yahoo's rolling 548-day share-count window, matching
    /// Python yfinance's `get_shares_full(start=None, end=None)`. Use
    /// [`Self::shares_between`] to request an explicit wider window.
    ///
    /// # Errors
    ///
    /// Returns a `YfError` if the network request fails or the API response cannot be parsed.
    pub async fn shares(&self, quarterly: bool) -> Result<Vec<ShareCount>, YfError> {
        self.shares_window(quarterly, None, None).await
    }

    /// Fetches historical shares outstanding within an explicit UTC time window.
    ///
    /// If `quarterly` is true, fetches quarterly data, otherwise annual data is fetched.
    ///
    /// # Errors
    ///
    /// Returns a `YfError` if the date range is invalid, the network request fails,
    /// or the API response cannot be parsed.
    pub async fn shares_between(
        &self,
        quarterly: bool,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<ShareCount>, YfError> {
        self.shares_window(quarterly, Some(start), Some(end)).await
    }

    async fn shares_window(
        &self,
        quarterly: bool,
        start: Option<DateTime<Utc>>,
        end: Option<DateTime<Utc>>,
    ) -> Result<Vec<ShareCount>, YfError> {
        api::shares(
            &self.client,
            &self.symbol,
            start,
            end,
            quarterly,
            &self.options,
        )
        .await
    }
}

pub(crate) fn calendar_from_quote_summary_raw(
    raw: &serde_json::value::RawValue,
) -> Result<Option<Calendar>, YfError> {
    api::calendar_from_quote_summary_raw(raw)
}
