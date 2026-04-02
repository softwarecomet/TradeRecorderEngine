-- migrations/20260308_create_financials_timescaledb_safe.sql

-- =========================
-- 1. BALANCE SHEETS
-- =========================
CREATE TABLE IF NOT EXISTS balance_sheets (
    id BIGSERIAL NOT NULL,
    symbol_id INT NOT NULL REFERENCES symbols(id) ON DELETE CASCADE,
    cik TEXT,
    period_end DATE NOT NULL,
    filing_date DATE NOT NULL,
    fiscal_quarter SMALLINT,
    fiscal_year INT,
    timeframe TEXT,

    -- Assets
    cash_and_equivalents BIGINT,
    receivables BIGINT,
    inventories BIGINT,
    other_current_assets BIGINT,
    total_current_assets BIGINT,
    property_plant_equipment_net BIGINT,
    goodwill BIGINT,
    other_assets BIGINT,
    total_assets BIGINT,

    -- Liabilities
    accounts_payable BIGINT,
    debt_current BIGINT,
    accrued_and_other_current_liabilities BIGINT,
    total_current_liabilities BIGINT,
    long_term_debt_and_capital_lease_obligations BIGINT,
    other_noncurrent_liabilities BIGINT,
    total_liabilities BIGINT,
    commitments_and_contingencies BIGINT,

    -- Equity
    common_stock BIGINT,
    accumulated_other_comprehensive_income BIGINT,
    retained_earnings_deficit BIGINT,
    other_equity BIGINT,
    total_equity_attributable_to_parent BIGINT,
    noncontrolling_interest BIGINT,
    total_equity BIGINT,

    total_liabilities_and_equity BIGINT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),

    PRIMARY KEY (id, period_end)  -- TimescaleDB requires period_end in PK
);

-- Convert to hypertable
SELECT create_hypertable('balance_sheets', 'period_end', if_not_exists => TRUE);

-- Optional unique constraint for symbol + filing
CREATE UNIQUE INDEX IF NOT EXISTS idx_balance_sheets_unique
ON balance_sheets(symbol_id, filing_date, period_end);

-- Regular indexes
CREATE INDEX IF NOT EXISTS idx_balance_sheets_period_symbol_filing
ON balance_sheets(period_end, symbol_id, filing_date);

CREATE INDEX IF NOT EXISTS idx_balance_sheets_filing
ON balance_sheets(filing_date);


-- =========================
-- 2. INCOME STATEMENTS
-- =========================
CREATE TABLE IF NOT EXISTS income_statements (
    id BIGSERIAL NOT NULL,
    symbol_id INT NOT NULL REFERENCES symbols(id) ON DELETE CASCADE,
    cik TEXT,
    period_end DATE NOT NULL,
    filing_date DATE NOT NULL,
    fiscal_quarter SMALLINT,
    fiscal_year INT,
    timeframe TEXT,

    revenue BIGINT,
    cost_of_revenue BIGINT,
    gross_profit BIGINT,
    selling_general_administrative BIGINT,
    research_development BIGINT,
    other_operating_expenses BIGINT,
    total_operating_expenses BIGINT,
    operating_income BIGINT,
    other_income_expense BIGINT,
    total_other_income_expense BIGINT,
    income_before_income_taxes BIGINT,
    income_taxes BIGINT,
    consolidated_net_income_loss BIGINT,
    net_income_loss_attributable_common_shareholders BIGINT,
    basic_earnings_per_share BIGINT,
    diluted_earnings_per_share BIGINT,
    basic_shares_outstanding BIGINT,
    diluted_shares_outstanding BIGINT,
    ebitda BIGINT,

    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),

    PRIMARY KEY (id, period_end)
);

SELECT create_hypertable('income_statements', 'period_end', if_not_exists => TRUE);

CREATE UNIQUE INDEX IF NOT EXISTS idx_income_statements_unique
ON income_statements(symbol_id, filing_date, period_end);

CREATE INDEX IF NOT EXISTS idx_income_statements_period_symbol_filing
ON income_statements(period_end, symbol_id, filing_date);

CREATE INDEX IF NOT EXISTS idx_income_statements_filing
ON income_statements(filing_date);


-- =========================
-- 3. CASH FLOW STATEMENTS
-- =========================
CREATE TABLE IF NOT EXISTS cash_flow_statements (
    id BIGSERIAL NOT NULL,
    symbol_id INT NOT NULL REFERENCES symbols(id) ON DELETE CASCADE,
    cik TEXT,
    period_end DATE NOT NULL,
    filing_date DATE NOT NULL,
    fiscal_quarter SMALLINT,
    fiscal_year INT,
    timeframe TEXT,

    net_income BIGINT,
    depreciation_depletion_and_amortization BIGINT,
    other_operating_activities BIGINT,
    change_in_other_operating_assets_and_liabilities_net BIGINT,
    cash_from_operating_activities_continuing_operations BIGINT,
    net_cash_from_operating_activities BIGINT,
    purchase_of_property_plant_and_equipment BIGINT,
    other_investing_activities BIGINT,
    net_cash_from_investing_activities_continuing_operations BIGINT,
    net_cash_from_investing_activities BIGINT,
    long_term_debt_issuances_repayments BIGINT,
    dividends BIGINT,
    other_financing_activities BIGINT,
    net_cash_from_financing_activities_continuing_operations BIGINT,
    net_cash_from_financing_activities BIGINT,
    change_in_cash_and_equivalents BIGINT,

    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),

    PRIMARY KEY (id, period_end)
);

SELECT create_hypertable('cash_flow_statements', 'period_end', if_not_exists => TRUE);

CREATE UNIQUE INDEX IF NOT EXISTS idx_cash_flow_statements_unique
ON cash_flow_statements(symbol_id, filing_date, period_end);

CREATE INDEX IF NOT EXISTS idx_cash_flow_statements_period_symbol_filing
ON cash_flow_statements(period_end, symbol_id, filing_date);

CREATE INDEX IF NOT EXISTS idx_cash_flow_statements_filing
ON cash_flow_statements(filing_date);