use sqlx::{PgPool, postgres::PgPoolOptions};
use crate::models::symbol::*;
use chrono::{DateTime, NaiveDate, Utc};

/// Full symbol row for gRPC (all columns from symbols table).
#[derive(Debug)]
pub struct SymbolRow {
    pub id: i32,
    pub ticker: String,
    pub name: String,
    pub active: bool,
    pub cik: Option<String>,
    pub composite_figi: Option<String>,
    pub share_class_figi: Option<String>,
    pub currency_name: Option<String>,
    pub locale: Option<String>,
    pub market: Option<String>,
    pub primary_exchange: Option<String>,
    pub type_: Option<String>,
    pub last_updated_utc: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
}

pub async fn init_pool(database_url: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(20)
        .connect(database_url)
        .await
        .expect("Failed to connect to DB")
}

pub async fn insert_symbol(pool: &PgPool, ticker: &Ticker) -> Result<i32, sqlx::Error> {
    let rec = sqlx::query!(
        r#"
        INSERT INTO symbols
        (ticker,name,market,locale,primary_exchange,type,active)
        VALUES ($1,$2,$3,$4,$5,$6,$7)
        ON CONFLICT (ticker)
        DO UPDATE SET name=EXCLUDED.name
        RETURNING id
        "#,
        ticker.ticker,
        ticker.name,
        ticker.market,
        ticker.locale,
        ticker.primary_exchange,
        ticker.ticker_type,
        ticker.active
    )
    .fetch_one(pool)
    .await?;

    Ok(rec.id)
}

/// Returns one symbol by ticker (for gRPC GetSymbol). Returns None if not found.
pub async fn get_symbol_by_ticker(pool: &PgPool, ticker: &str) -> Result<Option<SymbolRow>, sqlx::Error> {
    let row = sqlx::query!(
        r#"
        SELECT
            id,
            ticker,
            name,
            active,
            cik,
            composite_figi,
            share_class_figi,
            currency_name,
            locale,
            market,
            primary_exchange,
            "type" as type_,
            last_updated_utc,
            created_at
        FROM symbols
        WHERE ticker = $1
        "#,
        ticker
    )
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| SymbolRow {
        id: r.id,
        ticker: r.ticker,
        name: r.name,
        active: r.active.unwrap_or(true),
        cik: r.cik,
        composite_figi: r.composite_figi,
        share_class_figi: r.share_class_figi,
        currency_name: r.currency_name,
        locale: r.locale,
        market: r.market,
        primary_exchange: r.primary_exchange,
        type_: r.type_,
        last_updated_utc: r.last_updated_utc,
        created_at: r.created_at,
    }))
}

/// Returns all symbols with full columns (for gRPC).
pub async fn get_all_symbols(pool: &PgPool) -> Result<Vec<SymbolRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT
            id,
            ticker,
            name,
            active,
            cik,
            composite_figi,
            share_class_figi,
            currency_name,
            locale,
            market,
            primary_exchange,
            "type" as type_,
            last_updated_utc,
            created_at
        FROM symbols
        ORDER BY ticker
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| SymbolRow {
            id: r.id,
            ticker: r.ticker,
            name: r.name,
            active: r.active.unwrap_or(true),
            cik: r.cik,
            composite_figi: r.composite_figi,
            share_class_figi: r.share_class_figi,
            currency_name: r.currency_name,
            locale: r.locale,
            market: r.market,
            primary_exchange: r.primary_exchange,
            type_: r.type_,
            last_updated_utc: r.last_updated_utc,
            created_at: r.created_at,
        })
        .collect())
}

pub async fn get_symbols_from_db(
    pool: &PgPool,
) -> Result<Vec<Ticker>, sqlx::Error> {

    let rows = sqlx::query!(
        r#"
        SELECT
            ticker,
            name,
            market,
            locale,
            active,
            type as ticker_type,
            currency_name,
            primary_exchange
        FROM symbols
        ORDER BY ticker
        "#
    )
    .fetch_all(pool)
    .await?;

    let symbols = rows
        .into_iter()
        .map(|r| Ticker {
            ticker: r.ticker,
            name: r.name,
            market: r.market.unwrap_or_default(),
            locale: r.locale.unwrap_or_default(),
            active: r.active.unwrap_or(true),
            ticker_type: r.ticker_type.unwrap_or_default(),
            primary_exchange: r.primary_exchange.unwrap_or_default(),
        })
        .collect();

    Ok(symbols)
}

pub async fn insert_download_jobs(
    pool: &PgPool,
    symbols: &Vec<String>,
    ranges: &Vec<(String,String)>,
) -> Result<(), sqlx::Error> {
    
    let mut tx = pool.begin().await?;
    
    for symbol in symbols {
        for (start,end) in ranges {
            let start_date = start.parse::<NaiveDate>().unwrap();
            let end_date = end.parse::<NaiveDate>().unwrap();
            sqlx::query(
                "INSERT INTO download_jobs (symbol, start_date, end_date, status)
                 VALUES ($1, $2, $3, 'pending')
                 ON CONFLICT DO NOTHING"
            )
            .bind(symbol)
            .bind(start_date)
            .bind(end_date)
            .execute(&mut *tx)
            .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}


pub async fn update_download_jobs(
    pool:&PgPool,
    id:i32
)->Result<(),sqlx::Error>{

    sqlx::query!(
        "UPDATE download_jobs SET status='done' WHERE id=$1",
        id
    )
    .execute(pool)
    .await?;

    Ok(())
}


pub async fn symbols_exist(pool: &PgPool) -> Result<bool, sqlx::Error> {
    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM symbols"
    )
    .fetch_one(pool)
    .await?;
    Ok(count.0 > 0)
}

pub async fn download_jobs_exist(pool: &PgPool) -> Result<bool, sqlx::Error> {
    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM download_jobs"
    )
    .fetch_one(pool)
    .await?;
    Ok(count.0 > 0)
}

// pub async fn download_jobs_exist(pool: &PgPool) -> Result<bool, sqlx::Error> {
//     let count: (i64,) = sqlx::query_as(
//         "SELECT COUNT(*) FROM download_jobs"
//     )
//     .fetch_one(pool)
//     .await?;
//     Ok(count.0 > 0)
// }