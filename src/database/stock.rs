use sqlx::PgPool;
use crate::models::stock::*;
use chrono::{DateTime, Utc};

/// Row returned when querying stock data by ticker and date range.
#[derive(Debug)]
pub struct StockBarRow {
    pub ticker: String,
    pub time: DateTime<Utc>,
    pub open: Option<f64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub close: Option<f64>,
    pub volume: Option<i64>,
    pub vwap: Option<f64>,
    pub transactions: Option<i32>,
}

/// Fetches stock bars for a symbol between start_date and end_date (inclusive).
/// Dates are interpreted as UTC midnight.
pub async fn get_stock_data(
    pool: &PgPool,
    ticker: &str,
    start_date: DateTime<Utc>,
    end_date: DateTime<Utc>,
) -> Result<Vec<StockBarRow>, sqlx::Error> {
    let end_exclusive = end_date + chrono::Duration::days(1);
    let rows = sqlx::query!(
        r#"
        SELECT
            s.ticker,
            st.time,
            st.open,
            st.high,
            st.low,
            st.close,
            st.volume,
            st.vwap,
            st.transactions
        FROM stocks st
        JOIN symbols s ON s.id = st.symbol_id
        WHERE s.ticker = $1
          AND st.time >= $2
          AND st.time < $3
        ORDER BY st.time ASC
        "#,
        ticker,
        start_date,
        end_exclusive
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| StockBarRow {
            ticker: r.ticker,
            time: r.time,
            open: r.open,
            high: r.high,
            low: r.low,
            close: r.close,
            volume: r.volume,
            vwap: r.vwap,
            transactions: r.transactions,
        })
        .collect())
}

pub async fn insert_stock_batch(
    pool: &PgPool,
    symbol_id: i32,
    bars: &[StockResult],
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    for bar in bars {
        let ts = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(bar.t).unwrap();
        sqlx::query!(
            r#"
            INSERT INTO stocks
            (symbol_id,time,open,high,low,close,volume,vwap,transactions)
            VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
            ON CONFLICT DO NOTHING
            "#,
            symbol_id,
            ts,
            bar.o,
            bar.h,
            bar.l,
            bar.c,
            bar.v as f64,
            bar.vw,
            bar.n
        )
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}