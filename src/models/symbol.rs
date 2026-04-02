use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct SymbolResponse {
    pub next_url:  Option<String>,
    pub request_id: String,
    pub results: Vec<Ticker>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Ticker {
    pub ticker: String,
    pub name: String,
    pub market: String,
    pub locale: String,
    pub primary_exchange: String,
    #[serde(rename = "type")]
    pub ticker_type: String,
    pub active: bool,
}






//---------------database.rs file---------------------------//

// use sqlx::{PgPool, postgres::PgPoolOptions};
// use crate::models::Ticker;
// use crate::models::*;
// use chrono::NaiveDate;

// pub async fn init_pool(database_url: &str) -> PgPool {
//     PgPoolOptions::new()
//         .max_connections(20)
//         .connect(database_url)
//         .await
//         .expect("Failed to connect to DB")
// }

// pub async fn insert_symbol(pool: &PgPool, ticker: &Ticker) -> Result<i32, sqlx::Error> {
//     let rec = sqlx::query!(
//         r#"
//         INSERT INTO symbols
//         (ticker,name,market,locale,primary_exchange,type,active)
//         VALUES ($1,$2,$3,$4,$5,$6,$7)
//         ON CONFLICT (ticker)
//         DO UPDATE SET name=EXCLUDED.name
//         RETURNING id
//         "#,
//         ticker.ticker,
//         ticker.name,
//         ticker.market,
//         ticker.locale,
//         ticker.primary_exchange,
//         ticker.ticker_type,
//         ticker.active
//     )
//     .fetch_one(pool)
//     .await?;

//     Ok(rec.id)
// }

// pub async fn get_symbols_from_db(
//     pool: &PgPool,
// ) -> Result<Vec<Ticker>, sqlx::Error> {

//     let rows = sqlx::query!(
//         r#"
//         SELECT
//             ticker,
//             name,
//             market,
//             locale,
//             active,
//             type as ticker_type,
//             currency_name,
//             primary_exchange
//         FROM symbols
//         ORDER BY ticker
//         "#
//     )
//     .fetch_all(pool)
//     .await?;

//     let symbols = rows
//         .into_iter()
//         .map(|r| Ticker {
//             ticker: r.ticker,
//             name: r.name,
//             market: r.market.unwrap_or_default(),
//             locale: r.locale.unwrap_or_default(),
//             active: r.active.unwrap_or(true),
//             ticker_type: r.ticker_type.unwrap_or_default(),
//             primary_exchange: r.primary_exchange.unwrap_or_default(),
//         })
//         .collect();

//     Ok(symbols)
// }

// pub async fn insert_stock_batch(
//     pool: &PgPool,
//     symbol_id: i32,
//     bars: &[crate::models::StockResult],
// ) -> Result<(), sqlx::Error> {
//     let mut tx = pool.begin().await?;
//     for bar in bars {
//         let ts = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(bar.t).unwrap();
//         sqlx::query!(
//             r#"
//             INSERT INTO stocks
//             (symbol_id,time,open,high,low,close,volume,vwap,transactions)
//             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
//             ON CONFLICT DO NOTHING
//             "#,
//             symbol_id,
//             ts,
//             bar.o,
//             bar.h,
//             bar.l,
//             bar.c,
//             bar.v as f64,
//             bar.vw,
//             bar.n
//         )
//         .execute(&mut *tx)
//         .await?;
//     }
//     tx.commit().await?;
//     Ok(())
// }


// pub async fn insert_dividends(
//     pool: &PgPool,
//     symbol_id: i32,
//     dividends: &[crate::models::Dividend],
// ) -> Result<(), sqlx::Error> {
//     for dividend in dividends {
//         sqlx::query!(
//             r#"
//             INSERT INTO corporate_actions
//             (symbol_id,action_type,ex_date,declaration_date,record_date,payment_date,cash_amount,currency)
//             VALUES ($1,'dividend',$2,$3,$4,$5,$6,$7)
//             ON CONFLICT DO NOTHING
//             "#,
//             symbol_id,
//             dividend.ex_dividend_date,
//             dividend.declaration_date,
//             dividend.record_date,
//             dividend.pay_date,
//             dividend.cash_amount,
//             dividend.currency
//         )
//         .execute(pool)
//         .await.unwrap();
//     }
    
//     Ok(())
// }


// pub async fn insert_publisher(
//     pool: &sqlx::PgPool,
//     publisher: &Publisher,
// ) -> Result<i32, sqlx::Error> {

//     let id: i32 = sqlx::query_scalar(
//         r#"
//         INSERT INTO news_publishers (name, homepage_url, logo_url, favicon_url)
//         VALUES ($1,$2,$3,$4)
//         ON CONFLICT (name)
//         DO UPDATE SET name = EXCLUDED.name
//         RETURNING id
//         "#
//     )
//     .bind(&publisher.name)
//     .bind(&publisher.homepage_url)
//     .bind(&publisher.logo_url)
//     .bind(&publisher.favicon_url)
//     .fetch_one(pool)
//     .await?;

//     Ok(id)
// }

// pub async fn insert_news(
//     pool: &sqlx::PgPool,
//     article: &NewsArticle,
//     publisher_id: i32,
// ) -> Result<(), sqlx::Error> {

//     sqlx::query(
//         r#"
//         INSERT INTO news (
//             id,title,description,article_url,amp_url,
//             image_url,author,published_utc,publisher_id
//         )
//         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
//         ON CONFLICT (id) DO NOTHING
//         "#
//     )
//     .bind(&article.id)
//     .bind(&article.title)
//     .bind(&article.description)
//     .bind(&article.article_url)
//     .bind(&article.amp_url)
//     .bind(&article.image_url)
//     .bind(&article.author)
//     .bind(&article.published_utc)
//     .bind(publisher_id)
//     .execute(pool)
//     .await?;

//     Ok(())
// }

// pub async fn insert_news_symbol(
//     pool: &sqlx::PgPool,
//     news_id: &str,
//     symbol_id: i32,
// ) -> Result<(), sqlx::Error> {

//     sqlx::query(
//         r#"
//         INSERT INTO news_symbols (news_id, symbol_id)
//         VALUES ($1,$2)
//         ON CONFLICT DO NOTHING
//         "#
//     )
//     .bind(news_id)
//     .bind(symbol_id)
//     .execute(pool)
//     .await?;

//     Ok(())
// }

// pub async fn insert_keywords(
//     pool: &sqlx::PgPool,
//     news_id: &str,
//     keywords: &Vec<String>,
// ) -> Result<(), sqlx::Error> {

//     for keyword in keywords {
//         sqlx::query(
//             r#"
//             INSERT INTO news_keywords(news_id,keyword)
//             VALUES ($1,$2)
//             ON CONFLICT DO NOTHING
//             "#
//         )
//         .bind(news_id)
//         .bind(keyword)
//         .execute(pool)
//         .await?;
//     }

//     Ok(())
// }

// pub async fn insert_insight(
//     pool: &sqlx::PgPool,
//     news_id: &str,
//     symbol_id: i32,
//     sentiment: &Option<String>,
//     reasoning: &Option<String>,
// ) -> Result<(), sqlx::Error> {

//     sqlx::query(
//         r#"
//         INSERT INTO news_insights(
//             news_id,symbol_id,sentiment,sentiment_reasoning
//         )
//         VALUES ($1,$2,$3,$4)
//         ON CONFLICT DO NOTHING
//         "#
//     )
//     .bind(news_id)
//     .bind(symbol_id)
//     .bind(sentiment)
//     .bind(reasoning)
//     .execute(pool)
//     .await?;

//     Ok(())
// }

// pub async fn insert_download_jobs(
//     pool: &PgPool,
//     symbols: &Vec<String>,
//     ranges: &Vec<(String,String)>,
// ) -> Result<(), sqlx::Error> {
    
//     let mut tx = pool.begin().await?;
    
//     for symbol in symbols {
//         for (start,end) in ranges {
//             let start_date = start.parse::<NaiveDate>().unwrap();
//             let end_date = end.parse::<NaiveDate>().unwrap();
//             sqlx::query(
//                 "INSERT INTO download_jobs (symbol, start_date, end_date, status)
//                  VALUES ($1, $2, $3, 'pending')
//                  ON CONFLICT DO NOTHING"
//             )
//             .bind(symbol)
//             .bind(start_date)
//             .bind(end_date)
//             .execute(&mut *tx)
//             .await?;
//         }
//     }
//     tx.commit().await?;
//     Ok(())
// }


// pub async fn update_download_jobs(
//     pool:&PgPool,
//     id:i32
// )->Result<(),sqlx::Error>{

//     sqlx::query!(
//         "UPDATE download_jobs SET status='done' WHERE id=$1",
//         id
//     )
//     .execute(pool)
//     .await?;

//     Ok(())
// }


// pub async fn symbols_exist(pool: &PgPool) -> Result<bool, sqlx::Error> {
//     let count: (i64,) = sqlx::query_as(
//         "SELECT COUNT(*) FROM symbols"
//     )
//     .fetch_one(pool)
//     .await?;
//     Ok(count.0 > 0)
// }

// pub async fn download_jobs_exist(pool: &PgPool) -> Result<bool, sqlx::Error> {
//     let count: (i64,) = sqlx::query_as(
//         "SELECT COUNT(*) FROM download_jobs"
//     )
//     .fetch_one(pool)
//     .await?;
//     Ok(count.0 > 0)
// }