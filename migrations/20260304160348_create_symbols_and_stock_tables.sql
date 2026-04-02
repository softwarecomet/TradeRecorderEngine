-- =============================
-- 1️⃣ SYMBOLS TABLE
-- =============================
CREATE TABLE IF NOT EXISTS symbols (
    id                  SERIAL PRIMARY KEY,
    ticker              TEXT UNIQUE NOT NULL,
    name                TEXT NOT NULL,
    active              BOOLEAN DEFAULT TRUE,
    cik                 TEXT,
    composite_figi      TEXT,
    share_class_figi    TEXT,
    currency_name       TEXT,
    locale              TEXT,
    market              TEXT,
    primary_exchange    TEXT,
    type                TEXT,
    last_updated_utc    TIMESTAMPTZ,
    created_at          TIMESTAMPTZ DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_symbols_ticker
ON symbols(ticker);


-- =============================
-- 2️⃣ STOCKS TABLE (Time Series)
-- =============================
CREATE TABLE IF NOT EXISTS stocks (
    symbol_id      INTEGER NOT NULL REFERENCES symbols(id) ON DELETE CASCADE,
    time           TIMESTAMPTZ NOT NULL,

    open           DOUBLE PRECISION,
    high           DOUBLE PRECISION,
    low            DOUBLE PRECISION,
    close          DOUBLE PRECISION,

    volume         BIGINT,
    vwap           DOUBLE PRECISION,
    transactions   INTEGER,

    PRIMARY KEY (symbol_id, time)
);


-- =============================
-- 3️⃣ Convert to Hypertable
-- =============================
SELECT create_hypertable(
    'stocks',
    'time',
    if_not_exists => TRUE
);


-- =============================
-- 4️⃣ Performance Indexes
-- =============================
CREATE INDEX IF NOT EXISTS idx_stocks_symbol_time_desc
ON stocks (symbol_id, time DESC);

CREATE INDEX IF NOT EXISTS idx_stocks_time_desc
ON stocks (time DESC);
