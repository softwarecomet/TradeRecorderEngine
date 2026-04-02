-- =========================================
-- NEWS PUBLISHERS
-- =========================================
CREATE TABLE IF NOT EXISTS news_publishers (
    id SERIAL PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    homepage_url TEXT,
    logo_url TEXT,
    favicon_url TEXT
);

CREATE INDEX IF NOT EXISTS idx_news_publishers_name
ON news_publishers(name);


-- =========================================
-- NEWS TABLE
-- =========================================
CREATE TABLE IF NOT EXISTS news (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    article_url TEXT,
    amp_url TEXT,
    image_url TEXT,
    author TEXT,
    published_utc TIMESTAMPTZ NOT NULL,
    publisher_id INTEGER REFERENCES news_publishers(id),
    created_at TIMESTAMPTZ DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_news_published
ON news(published_utc DESC);


-- =========================================
-- NEWS ↔ SYMBOL RELATION
-- =========================================
CREATE TABLE IF NOT EXISTS news_symbols (
    news_id TEXT REFERENCES news(id) ON DELETE CASCADE,
    symbol_id INTEGER REFERENCES symbols(id) ON DELETE CASCADE,
    PRIMARY KEY (news_id, symbol_id)
);

CREATE INDEX IF NOT EXISTS idx_news_symbols_symbol
ON news_symbols(symbol_id);

CREATE INDEX IF NOT EXISTS idx_news_symbols_symbol_news
ON news_symbols(symbol_id, news_id);


-- =========================================
-- NEWS KEYWORDS
-- =========================================
CREATE TABLE IF NOT EXISTS news_keywords (
    news_id TEXT REFERENCES news(id) ON DELETE CASCADE,
    keyword TEXT NOT NULL,
    PRIMARY KEY(news_id, keyword)
);

CREATE INDEX IF NOT EXISTS idx_news_keywords_keyword
ON news_keywords(keyword);


-- =========================================
-- NEWS SENTIMENT / INSIGHTS
-- =========================================
CREATE TABLE IF NOT EXISTS news_insights (
    news_id TEXT REFERENCES news(id) ON DELETE CASCADE,
    symbol_id INTEGER REFERENCES symbols(id) ON DELETE CASCADE,
    sentiment TEXT,
    sentiment_reasoning TEXT,
    PRIMARY KEY(news_id, symbol_id)
);

CREATE INDEX IF NOT EXISTS idx_news_insights_symbol
ON news_insights(symbol_id);