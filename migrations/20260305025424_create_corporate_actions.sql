CREATE TABLE corporate_actions (
    id SERIAL PRIMARY KEY,
    symbol_id INTEGER NOT NULL REFERENCES symbols(id) ON DELETE CASCADE,
    action_type TEXT NOT NULL, -- 'dividend' or 'split'
    ex_date TEXT NOT NULL,
    declaration_date TEXT,
    record_date TEXT,
    payment_date TEXT,
    cash_amount NUMERIC,
    split_ratio NUMERIC,
    currency TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(symbol_id, action_type, ex_date)
);

CREATE INDEX idx_corp_symbol_date
ON corporate_actions(symbol_id, ex_date);