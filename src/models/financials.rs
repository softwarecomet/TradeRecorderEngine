use chrono::{NaiveDate};
use serde::Deserialize;

#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone)]

pub struct BalanceSheetResponse {
    pub results: Option<Vec<BalanceSheet>>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone)]
pub struct BalanceSheet {
    pub symbol_id: i32,
    pub cik: Option<String>,
    pub period_end: NaiveDate,
    pub filing_date: NaiveDate,
    pub fiscal_quarter: Option<i16>,
    pub fiscal_year: Option<i32>,
    pub timeframe: Option<String>,

    pub cash_and_equivalents: Option<i64>,
    pub receivables: Option<i64>,
    pub inventories: Option<i64>,
    pub other_current_assets: Option<i64>,
    pub total_current_assets: Option<i64>,
    pub property_plant_equipment_net: Option<i64>,
    pub goodwill: Option<i64>,
    pub other_assets: Option<i64>,
    pub total_assets: Option<i64>,

    pub accounts_payable: Option<i64>,
    pub debt_current: Option<i64>,
    pub accrued_and_other_current_liabilities: Option<i64>,
    pub total_current_liabilities: Option<i64>,
    pub long_term_debt_and_capital_lease_obligations: Option<i64>,
    pub other_noncurrent_liabilities: Option<i64>,
    pub total_liabilities: Option<i64>,
    pub commitments_and_contingencies: Option<i64>,

    pub common_stock: Option<i64>,
    pub accumulated_other_comprehensive_income: Option<i64>,
    pub retained_earnings_deficit: Option<i64>,
    pub other_equity: Option<i64>,
    pub total_equity_attributable_to_parent: Option<i64>,
    pub noncontrolling_interest: Option<i64>,
    pub total_equity: Option<i64>,

    pub total_liabilities_and_equity: Option<i64>,
}


#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone)]
pub struct CashFlowResponse {
    pub results: Option<Vec<CashFlow>>,
}


#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone)]
pub struct CashFlow {
    pub symbol_id: i32,
    pub cik: String,
    pub period_end: NaiveDate,
    pub filing_date: NaiveDate,
    pub fiscal_quarter: u8,
    pub fiscal_year: i32,
    pub timeframe: String,

    pub net_income: i64,
    pub depreciation_depletion_and_amortization: i64,
    pub other_operating_activities: i64,
    pub change_in_other_operating_assets_and_liabilities_net: i64,
    pub cash_from_operating_activities_continuing_operations: i64,
    pub net_cash_from_operating_activities: i64,
    pub purchase_of_property_plant_and_equipment: i64,
    pub other_investing_activities: i64,
    pub net_cash_from_investing_activities_continuing_operations: i64,
    pub net_cash_from_investing_activities: i64,
    pub long_term_debt_issuances_repayments: i64,
    pub dividends: i64,
    pub other_financing_activities: i64,
    pub net_cash_from_financing_activities_continuing_operations: i64,
    pub net_cash_from_financing_activities: i64,
    pub change_in_cash_and_equivalents: i64,
}




#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone)]
pub struct IncomeStatementResponse {
    pub results: Option<Vec<IncomeStatement>>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone)]
pub struct IncomeStatement {
    pub cik: String,
    pub period_end: NaiveDate,
    pub filing_date: NaiveDate,
    pub fiscal_quarter: u8,
    pub fiscal_year: i32,
    pub timeframe: String,

    pub revenue: i64,
    pub cost_of_revenue: i64,
    pub gross_profit: i64,
    pub selling_general_administrative: i64,
    pub research_development: i64,
    pub other_operating_expenses: i64,
    pub total_operating_expenses: i64,
    pub operating_income: i64,
    pub other_income_expense: i64,
    pub total_other_income_expense: i64,
    pub income_before_income_taxes: i64,
    pub income_taxes: i64,
    pub consolidated_net_income_loss: i64,
    pub net_income_loss_attributable_common_shareholders: i64,
    pub basic_earnings_per_share: i64,
    pub diluted_earnings_per_share: i64,
    pub basic_shares_outstanding: i64,
    pub diluted_shares_outstanding: i64,
    pub ebitda: i64,
}