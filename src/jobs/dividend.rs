use crate::database::devidend::*;
use crate::models::dividend::*;
use crate::api::fetch_with_retry;
use sqlx::PgPool;
use reqwest::Client;

pub async fn run_dividend_update(pool: &PgPool, client: &Client, base_url: &str, api_key: &str) {
    println!("DIVIDEND UPDATE");
    let symbols = sqlx::query!("SELECT id,ticker FROM symbols").fetch_all(pool).await.unwrap();
    for symbol in symbols {
        let url = format!("{}stocks/v1/dividends?ticker={}&limit=10000&sort=ticker.asc&apiKey={}", base_url, symbol.ticker, api_key);
        let resp = fetch_with_retry(client, &url).await.unwrap();
        if resp.status().is_success() {
            let body: DividendResponse = resp.json().await.unwrap();
            if let Some(divs) = body.results {
                insert_dividends(pool, symbol.id,&divs).await;
                println!("Dividends {}", symbol.ticker);
            }
        }
    }
}

pub async fn get_adjusted_prices(
    pool: &PgPool,
    symbol_id: i32,
) -> Result<(), sqlx::Error> {

    let rows = sqlx::query!(
        r#"
        SELECT
            time,
            open,
            high,
            low,
            close,
            volume
        FROM stocks_adjusted
        WHERE symbol_id = $1
        ORDER BY time
        "#,
        symbol_id
    )
    .fetch_all(pool)
    .await?;

    for r in rows {
        println!(
            "{:?} O:{:?} H:{:?} L:{:?} C:{:?}",
            r.time,
            r.open,
            r.high,
            r.low,
            r.close
        );
    }

    Ok(())
}