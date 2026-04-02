use crate::database::stock::*;
use crate::models::stock::*;
use crate::api::fetch_with_retry;
use sqlx::PgPool;
use reqwest::Client;
use chrono::{ Datelike, Duration as ChronoDuration, Utc,Timelike, Weekday};


pub async fn run_daily_update(pool: &PgPool, client: &Client, base_url: &str, api_key: &str) {
    println!("DAILY UPDATE");
    loop {
        let now = Utc::now();
        let hour = now.hour();
        let minute = now.minute();
        println!("current time {}", now);
        // Run only at 16:30 ET → 21:30 UTC
        if hour == 21 && minute == 30 && is_market_open_day() {
            let symbols = sqlx::query!("SELECT id,ticker FROM symbols").fetch_all(pool).await.unwrap();
            for symbol in symbols {
                let from = (Utc::now()-ChronoDuration::days(3)).date_naive().to_string();
                let to = Utc::now().date_naive().to_string();
                let url = format!("{}v2/aggs/ticker/{}/range/1/minute/{}/{}?apiKey={}",
                                base_url, symbol.ticker, to, to, api_key);
                let resp = fetch_with_retry(client, &url).await.unwrap();
                if resp.status().is_success() {
                    let body: StockResponse = resp.json().await.unwrap();
                    if let Some(bars) = body.results {
                        insert_stock_batch(pool, symbol.id, &bars).await.unwrap();
                        println!("Updated {}", symbol.ticker);
                    }
                }
            }
        } else {
            print!("Trading is not closed yet")
        }
    }
}

fn is_market_open_day() -> bool {
    let today = Utc::now();
        match today.weekday() {
        Weekday::Sat | Weekday::Sun => false, // weekends are closed
        _ => true,
    }
}