use sqlx::PgPool;
use crate::models::financials::*;

// ---- Read helpers for gRPC ----

/// Balance sheet row for gRPC (subset of columns).
#[derive(Debug)]
pub struct BalanceSheetRow {
    pub ticker: String,
    pub period_end: chrono::NaiveDate,
    pub filing_date: chrono::NaiveDate,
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
    pub common_stock: Option<i64>,
    pub retained_earnings_deficit: Option<i64>,
    pub total_equity: Option<i64>,
    pub total_liabilities_and_equity: Option<i64>,
}

/// Income statement row for gRPC (subset of columns).
#[derive(Debug)]
pub struct IncomeStatementRow {
    pub ticker: String,
    pub period_end: chrono::NaiveDate,
    pub filing_date: chrono::NaiveDate,
    pub fiscal_quarter: Option<i16>,
    pub fiscal_year: Option<i32>,
    pub timeframe: Option<String>,
    pub revenue: Option<i64>,
    pub cost_of_revenue: Option<i64>,
    pub gross_profit: Option<i64>,
    pub total_operating_expenses: Option<i64>,
    pub operating_income: Option<i64>,
    pub net_income_loss_attributable_common_shareholders: Option<i64>,
    pub basic_earnings_per_share: Option<i64>,
    pub diluted_earnings_per_share: Option<i64>,
    pub ebitda: Option<i64>,
}

/// Cash flow statement row for gRPC (subset of columns).
#[derive(Debug)]
pub struct CashFlowStatementRow {
    pub ticker: String,
    pub period_end: chrono::NaiveDate,
    pub filing_date: chrono::NaiveDate,
    pub fiscal_quarter: Option<i16>,
    pub fiscal_year: Option<i32>,
    pub timeframe: Option<String>,
    pub net_income: Option<i64>,
    pub net_cash_from_operating_activities: Option<i64>,
    pub net_cash_from_investing_activities: Option<i64>,
    pub net_cash_from_financing_activities: Option<i64>,
    pub change_in_cash_and_equivalents: Option<i64>,
}

pub async fn get_balance_sheets(
    pool: &PgPool,
    ticker: &str,
) -> Result<Vec<BalanceSheetRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT
            s.ticker,
            b.period_end,
            b.filing_date,
            b.fiscal_quarter,
            b.fiscal_year,
            b.timeframe,
            b.cash_and_equivalents,
            b.receivables,
            b.inventories,
            b.other_current_assets,
            b.total_current_assets,
            b.property_plant_equipment_net,
            b.goodwill,
            b.other_assets,
            b.total_assets,
            b.accounts_payable,
            b.debt_current,
            b.accrued_and_other_current_liabilities,
            b.total_current_liabilities,
            b.long_term_debt_and_capital_lease_obligations,
            b.other_noncurrent_liabilities,
            b.total_liabilities,
            b.common_stock,
            b.retained_earnings_deficit,
            b.total_equity,
            b.total_liabilities_and_equity
        FROM balance_sheets b
        JOIN symbols s ON s.id = b.symbol_id
        WHERE s.ticker = $1
        ORDER BY b.period_end DESC, b.filing_date DESC
        LIMIT 500
        "#,
        ticker
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| BalanceSheetRow {
            ticker: r.ticker,
            period_end: r.period_end,
            filing_date: r.filing_date,
            fiscal_quarter: r.fiscal_quarter,
            fiscal_year: r.fiscal_year,
            timeframe: r.timeframe,
            cash_and_equivalents: r.cash_and_equivalents,
            receivables: r.receivables,
            inventories: r.inventories,
            other_current_assets: r.other_current_assets,
            total_current_assets: r.total_current_assets,
            property_plant_equipment_net: r.property_plant_equipment_net,
            goodwill: r.goodwill,
            other_assets: r.other_assets,
            total_assets: r.total_assets,
            accounts_payable: r.accounts_payable,
            debt_current: r.debt_current,
            accrued_and_other_current_liabilities: r.accrued_and_other_current_liabilities,
            total_current_liabilities: r.total_current_liabilities,
            long_term_debt_and_capital_lease_obligations: r.long_term_debt_and_capital_lease_obligations,
            other_noncurrent_liabilities: r.other_noncurrent_liabilities,
            total_liabilities: r.total_liabilities,
            common_stock: r.common_stock,
            retained_earnings_deficit: r.retained_earnings_deficit,
            total_equity: r.total_equity,
            total_liabilities_and_equity: r.total_liabilities_and_equity,
        })
        .collect())
}

pub async fn get_income_statements(
    pool: &PgPool,
    ticker: &str,
) -> Result<Vec<IncomeStatementRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT
            s.ticker,
            i.period_end,
            i.filing_date,
            i.fiscal_quarter,
            i.fiscal_year,
            i.timeframe,
            i.revenue,
            i.cost_of_revenue,
            i.gross_profit,
            i.total_operating_expenses,
            i.operating_income,
            i.net_income_loss_attributable_common_shareholders,
            i.basic_earnings_per_share,
            i.diluted_earnings_per_share,
            i.ebitda
        FROM income_statements i
        JOIN symbols s ON s.id = i.symbol_id
        WHERE s.ticker = $1
        ORDER BY i.period_end DESC, i.filing_date DESC
        LIMIT 500
        "#,
        ticker
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| IncomeStatementRow {
            ticker: r.ticker,
            period_end: r.period_end,
            filing_date: r.filing_date,
            fiscal_quarter: r.fiscal_quarter,
            fiscal_year: r.fiscal_year,
            timeframe: r.timeframe,
            revenue: r.revenue,
            cost_of_revenue: r.cost_of_revenue,
            gross_profit: r.gross_profit,
            total_operating_expenses: r.total_operating_expenses,
            operating_income: r.operating_income,
            net_income_loss_attributable_common_shareholders: r.net_income_loss_attributable_common_shareholders,
            basic_earnings_per_share: r.basic_earnings_per_share,
            diluted_earnings_per_share: r.diluted_earnings_per_share,
            ebitda: r.ebitda,
        })
        .collect())
}

pub async fn get_cash_flow_statements(
    pool: &PgPool,
    ticker: &str,
) -> Result<Vec<CashFlowStatementRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT
            s.ticker,
            c.period_end,
            c.filing_date,
            c.fiscal_quarter,
            c.fiscal_year,
            c.timeframe,
            c.net_income,
            c.net_cash_from_operating_activities,
            c.net_cash_from_investing_activities,
            c.net_cash_from_financing_activities,
            c.change_in_cash_and_equivalents
        FROM cash_flow_statements c
        JOIN symbols s ON s.id = c.symbol_id
        WHERE s.ticker = $1
        ORDER BY c.period_end DESC, c.filing_date DESC
        LIMIT 500
        "#,
        ticker
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| CashFlowStatementRow {
            ticker: r.ticker,
            period_end: r.period_end,
            filing_date: r.filing_date,
            fiscal_quarter: r.fiscal_quarter,
            fiscal_year: r.fiscal_year,
            timeframe: r.timeframe,
            net_income: r.net_income,
            net_cash_from_operating_activities: r.net_cash_from_operating_activities,
            net_cash_from_investing_activities: r.net_cash_from_investing_activities,
            net_cash_from_financing_activities: r.net_cash_from_financing_activities,
            change_in_cash_and_equivalents: r.change_in_cash_and_equivalents,
        })
        .collect())
}

pub async fn insert_balance_sheet(
    pool: &PgPool,
    symbol_id: i32,
    balances: &[BalanceSheet],
) -> Result<(), sqlx::Error> {

    for b in balances {
        sqlx::query(
        r#"
        INSERT INTO balance_sheets (
                symbol_id,
                cik,
                period_end,
                filing_date,
                fiscal_quarter,
                fiscal_year,
                timeframe,
                cash_and_equivalents,
                receivables,
                inventories,
                other_current_assets,
                total_current_assets,
                property_plant_equipment_net,
                goodwill,
                other_assets,
                total_assets,
                accounts_payable,
                debt_current,
                accrued_and_other_current_liabilities,
                total_current_liabilities,
                long_term_debt_and_capital_lease_obligations,
                other_noncurrent_liabilities,
                total_liabilities,
                commitments_and_contingencies,
                common_stock,
                accumulated_other_comprehensive_income,
                retained_earnings_deficit,
                other_equity,
                total_equity_attributable_to_parent,
                noncontrolling_interest,
                total_equity,
                total_liabilities_and_equity
                )
        VALUES (
            $1,$2,$3,$4,$5,$6,$7,
            $8,$9,$10,$11,$12,$13,$14,$15,$16,
            $17,$18,$19,$20,$21,$22,$23,$24,
            $25,$26,$27,$28,$29,$30,$31,$32
        )
        ON CONFLICT (symbol_id, filing_date, period_end)
        DO NOTHING
        "#
        )
        .bind(symbol_id)
        .bind(&b.cik)
        .bind(b.period_end)
        .bind(b.filing_date)
        .bind(b.fiscal_quarter)
        .bind(b.fiscal_year)
        .bind(&b.timeframe)

        .bind(b.cash_and_equivalents)
        .bind(b.receivables)
        .bind(b.inventories)
        .bind(b.other_current_assets)
        .bind(b.total_current_assets)
        .bind(b.property_plant_equipment_net)
        .bind(b.goodwill)
        .bind(b.other_assets)
        .bind(b.total_assets)

        .bind(b.accounts_payable)
        .bind(b.debt_current)
        .bind(b.accrued_and_other_current_liabilities)
        .bind(b.total_current_liabilities)
        .bind(b.long_term_debt_and_capital_lease_obligations)
        .bind(b.other_noncurrent_liabilities)
        .bind(b.total_liabilities)
        .bind(b.commitments_and_contingencies)

        .bind(b.common_stock)
        .bind(b.accumulated_other_comprehensive_income)
        .bind(b.retained_earnings_deficit)
        .bind(b.other_equity)
        .bind(b.total_equity_attributable_to_parent)
        .bind(b.noncontrolling_interest)
        .bind(b.total_equity)

        .bind(b.total_liabilities_and_equity)

        .execute(pool)
        .await?;
    }

    Ok(())
}


/// Insert cash flow data into `cash_flow_statements` table
pub async fn insert_cashflow(
    pool: &PgPool,
    symbol_id: i32,         // you need to resolve this from symbols table
    cashflows: &[CashFlow],
) -> Result<(), sqlx::Error> {
    // Loop over tickers in case there are multiple
    for cashflow in cashflows {
        sqlx::query!(
            r#"
            INSERT INTO cash_flow_statements (
                symbol_id,
                cik,
                period_end,
                filing_date,
                fiscal_quarter,
                fiscal_year,
                timeframe,
                net_income,
                depreciation_depletion_and_amortization,
                other_operating_activities,
                change_in_other_operating_assets_and_liabilities_net,
                cash_from_operating_activities_continuing_operations,
                net_cash_from_operating_activities,
                purchase_of_property_plant_and_equipment,
                other_investing_activities,
                net_cash_from_investing_activities_continuing_operations,
                net_cash_from_investing_activities,
                long_term_debt_issuances_repayments,
                dividends,
                other_financing_activities,
                net_cash_from_financing_activities_continuing_operations,
                net_cash_from_financing_activities,
                change_in_cash_and_equivalents
            )
            VALUES (
                $1,$2,$3,$4,$5,$6,$7,
                $8,$9,$10,$11,$12,$13,$14,$15,
                $16,$17,$18,$19,$20,$21,$22,$23
            )
            ON CONFLICT (id, period_end) DO NOTHING
            "#,
            symbol_id,
            cashflow.cik,
            cashflow.period_end,
            cashflow.filing_date,
            cashflow.fiscal_quarter as i16,
            cashflow.fiscal_year,
            cashflow.timeframe,
            cashflow.net_income,
            cashflow.depreciation_depletion_and_amortization,
            cashflow.other_operating_activities,
            cashflow.change_in_other_operating_assets_and_liabilities_net,
            cashflow.cash_from_operating_activities_continuing_operations,
            cashflow.net_cash_from_operating_activities,
            cashflow.purchase_of_property_plant_and_equipment,
            cashflow.other_investing_activities,
            cashflow.net_cash_from_investing_activities_continuing_operations,
            cashflow.net_cash_from_investing_activities,
            cashflow.long_term_debt_issuances_repayments,
            cashflow.dividends,
            cashflow.other_financing_activities,
            cashflow.net_cash_from_financing_activities_continuing_operations,
            cashflow.net_cash_from_financing_activities,
            cashflow.change_in_cash_and_equivalents
        )
        .execute(pool)
        .await?;
    }

    Ok(())
}


/// Insert an IncomeStatement into the database
pub async fn insert_income_statement(
    pool: &PgPool,
    symbol_id: i32,
    incomes: &[IncomeStatement],
) -> Result<(), sqlx::Error> {
    for income in incomes {
        sqlx::query!(
        r#"
        INSERT INTO income_statements (
            symbol_id,
            cik,
            period_end,
            filing_date,
            fiscal_quarter,
            fiscal_year,
            timeframe,
            revenue,
            cost_of_revenue,
            gross_profit,
            selling_general_administrative,
            research_development,
            other_operating_expenses,
            total_operating_expenses,
            operating_income,
            other_income_expense,
            total_other_income_expense,
            income_before_income_taxes,
            income_taxes,
            consolidated_net_income_loss,
            net_income_loss_attributable_common_shareholders,
            basic_earnings_per_share,
            diluted_earnings_per_share,
            basic_shares_outstanding,
            diluted_shares_outstanding,
            ebitda
        )
        VALUES (
            $1,$2,$3,$4,$5,$6,$7,
            $8,$9,$10,$11,$12,$13,$14,$15,
            $16,$17,$18,$19,$20,$21,$22,$23,$24,$25,$26
        )
        ON CONFLICT (id, period_end) DO NOTHING
        "#,
        symbol_id,
        income.cik,
        income.period_end,
        income.filing_date,
        income.fiscal_quarter as i16,
        income.fiscal_year,
        income.timeframe,
        income.revenue,
        income.cost_of_revenue,
        income.gross_profit,
        income.selling_general_administrative,
        income.research_development,
        income.other_operating_expenses,
        income.total_operating_expenses,
        income.operating_income,
        income.other_income_expense,
        income.total_other_income_expense,
        income.income_before_income_taxes,
        income.income_taxes,
        income.consolidated_net_income_loss,
        income.net_income_loss_attributable_common_shareholders,
        income.basic_earnings_per_share,
        income.diluted_earnings_per_share,
        income.basic_shares_outstanding,
        income.diluted_shares_outstanding,
        income.ebitda
        )
        .execute(pool)
        .await?;
    }
    

    Ok(())
}