use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::models::news::*;

/// Row returned when querying news for gRPC.
#[derive(Debug)]
pub struct NewsRow {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub article_url: Option<String>,
    pub amp_url: Option<String>,
    pub image_url: Option<String>,
    pub author: Option<String>,
    pub published_utc: DateTime<Utc>,
    pub publisher_name: String,
    pub tickers: Vec<String>,
}

/// Fetches news; optionally filter by ticker and/or date range (inclusive).
pub async fn get_news(
    pool: &PgPool,
    ticker: Option<&str>,
    start_utc: Option<DateTime<Utc>>,
    end_utc: Option<DateTime<Utc>>,
) -> Result<Vec<NewsRow>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT
            n.id,
            n.title,
            n.description,
            n.article_url,
            n.amp_url,
            n.image_url,
            n.author,
            n.published_utc,
            COALESCE(p.name, '') as publisher_name,
            COALESCE(
                (SELECT array_agg(s.ticker ORDER BY s.ticker) FROM news_symbols ns JOIN symbols s ON s.id = ns.symbol_id WHERE ns.news_id = n.id),
                ARRAY[]::text[]
            ) as "tickers!"
        FROM news n
        LEFT JOIN news_publishers p ON p.id = n.publisher_id
        WHERE
            ($1::text IS NULL OR EXISTS (
                SELECT 1 FROM news_symbols ns
                JOIN symbols s ON s.id = ns.symbol_id
                WHERE ns.news_id = n.id AND s.ticker = $1
            ))
            AND ($2::timestamptz IS NULL OR n.published_utc >= $2)
            AND ($3::timestamptz IS NULL OR n.published_utc <= $3)
        ORDER BY n.published_utc DESC
        LIMIT 1000
        "#,
        ticker,
        start_utc,
        end_utc
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| NewsRow {
            id: r.id,
            title: r.title,
            description: r.description,
            article_url: r.article_url,
            amp_url: r.amp_url,
            image_url: r.image_url,
            author: r.author,
            published_utc: r.published_utc,
            publisher_name: r.publisher_name.unwrap_or_default(),
            tickers: r.tickers,
        })
        .collect())
}

pub async fn insert_publisher(
    pool: &sqlx::PgPool,
    publisher: &Publisher,
) -> Result<i32, sqlx::Error> {

    let id: i32 = sqlx::query_scalar(
        r#"
        INSERT INTO news_publishers (name, homepage_url, logo_url, favicon_url)
        VALUES ($1,$2,$3,$4)
        ON CONFLICT (name)
        DO UPDATE SET name = EXCLUDED.name
        RETURNING id
        "#
    )
    .bind(&publisher.name)
    .bind(&publisher.homepage_url)
    .bind(&publisher.logo_url)
    .bind(&publisher.favicon_url)
    .fetch_one(pool)
    .await?;

    Ok(id)
}

pub async fn insert_news(
    pool: &sqlx::PgPool,
    article: &NewsArticle,
    publisher_id: i32,
) -> Result<(), sqlx::Error> {

    sqlx::query(
        r#"
        INSERT INTO news (
            id,title,description,article_url,amp_url,
            image_url,author,published_utc,publisher_id
        )
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)
        ON CONFLICT (id) DO NOTHING
        "#
    )
    .bind(&article.id)
    .bind(&article.title)
    .bind(&article.description)
    .bind(&article.article_url)
    .bind(&article.amp_url)
    .bind(&article.image_url)
    .bind(&article.author)
    .bind(&article.published_utc)
    .bind(publisher_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn insert_news_symbol(
    pool: &sqlx::PgPool,
    news_id: &str,
    symbol_id: i32,
) -> Result<(), sqlx::Error> {

    sqlx::query(
        r#"
        INSERT INTO news_symbols (news_id, symbol_id)
        VALUES ($1,$2)
        ON CONFLICT DO NOTHING
        "#
    )
    .bind(news_id)
    .bind(symbol_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn insert_keywords(
    pool: &sqlx::PgPool,
    news_id: &str,
    keywords: &Vec<String>,
) -> Result<(), sqlx::Error> {

    for keyword in keywords {
        sqlx::query(
            r#"
            INSERT INTO news_keywords(news_id,keyword)
            VALUES ($1,$2)
            ON CONFLICT DO NOTHING
            "#
        )
        .bind(news_id)
        .bind(keyword)
        .execute(pool)
        .await?;
    }

    Ok(())
}

pub async fn insert_insight(
    pool: &sqlx::PgPool,
    news_id: &str,
    symbol_id: i32,
    sentiment: &Option<String>,
    reasoning: &Option<String>,
) -> Result<(), sqlx::Error> {

    sqlx::query(
        r#"
        INSERT INTO news_insights(
            news_id,symbol_id,sentiment,sentiment_reasoning
        )
        VALUES ($1,$2,$3,$4)
        ON CONFLICT DO NOTHING
        "#
    )
    .bind(news_id)
    .bind(symbol_id)
    .bind(sentiment)
    .bind(reasoning)
    .execute(pool)
    .await?;

    Ok(())
}