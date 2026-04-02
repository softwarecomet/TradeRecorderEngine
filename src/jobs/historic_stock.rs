use crate::database::stock::*;
use crate::database::symbol::*;
use crate::models::symbol::*;
use crate::models::stock::*;
use crate::api::fetch_with_retry;
use sqlx::PgPool;
use reqwest::Client;
use chrono::{NaiveDate, Datelike, Utc};


pub async fn get_symbols(
    pool: &PgPool,
    client: &Client,
    base_url: &str,
    api_key: &str,
) -> Result<Vec<Ticker>, Box<dyn std::error::Error>> {
    println!("GET Symbol START");

    let mut url = format!(
        "{}v3/reference/tickers?market=stocks&active=true&limit=1000&apiKey={}", 
        base_url, 
        api_key
    );
    
    let mut total_symbols = 0;
    let mut all_symbols: Vec<Ticker> = Vec::new();
    loop {
        let symbols: SymbolResponse = client
            .get(&url)
            .send()
            .await?
            .json()
            .await?;

        for ticker in &symbols.results {
            println!("{}", ticker.ticker);
            insert_symbol(pool, &ticker).await?;
        }

        total_symbols += symbols.results.len();
        all_symbols.extend(symbols.results);

        if let Some(next) = symbols.next_url {
            url = format!("{}&apiKey={}", next, api_key);
        } else {
            break;
        }
    }
    println!("Total symbols downloaded: {}", total_symbols);
    println!("Before return");
    println!("symbol size: {}", all_symbols.len());
    println!("After print");
    Ok((all_symbols))
}

pub async fn run_backfill(
    pool: &PgPool,
    client: &Client,
    base_url: &str,
    api_key: &str,
) -> Result<(), Box<dyn std::error::Error>> {

    println!("BACKFILL START");

    let current_year = Utc::now().year();

    let ranges = crate::utils::DateRangeGenerator::new(
        current_year - 1,
        current_year,
    )
    .generate_three_months_ranges();

    let symbols = if symbols_exist(pool).await? {
        println!("Symbols already exist. Loading from DB...");
        get_symbols_from_db(pool).await?
    } else {
        println!("Downloading symbols from API...");
        let s = get_symbols(pool, client, base_url, api_key).await?;

        s
    };

    let symbol_list: Vec<String> = symbols
        .iter()
        .map(|s| s.ticker.clone())
        .collect();
    println!("symbol_list_size: {}",symbol_list.len());

    if !download_jobs_exist(pool).await? {
        // database::insert_download_jobs(pool, &symbol_list, &ranges).await?;
        match insert_download_jobs(pool, &symbol_list, &ranges).await {
            Ok(_) => println!("insert_download_jobs finished"),
            Err(e) => println!("insert_download_jobs error: {:?}", e),
        }
    } else {
        println!("Download jobs already exist. Resuming...");
    }

    for ticker in symbols {
        let symbol_id = insert_symbol(pool, &ticker).await?;
        for (start, end) in &ranges {
            let start_date = start.parse::<NaiveDate>()?;
            let end_date = end.parse::<NaiveDate>()?;
            // check job status
            println!("checking download_status{}-{}",start_date, end_date);
            let job = sqlx::query!(
                r#"
                SELECT id,status
                FROM download_jobs
                WHERE symbol=$1
                AND start_date=$2
                AND end_date=$3
                "#,
                ticker.ticker,
                start_date,
                end_date
            )
            .fetch_optional(pool)
            .await?;   

            let job = match job {
                Some(j) => j,
                None => continue,
            };
            // skip already finished jobs
            if job.status == "done" {
                println!("job status == done");
                continue;
            }

            println!("Downloading {} {} - {}", ticker.ticker, start, end);
            let stock_url = format!(
                "{}v2/aggs/ticker/{}/range/1/minute/{}/{}?limit=10000&apiKey={}",
                base_url,
                ticker.ticker,
                start,
                end,
                api_key
            );
            // network request
            let resp = match fetch_with_retry(client, &stock_url).await {
                Ok(r) => r,
                Err(e) => {
                    println!("Network error: {}", e);
                    println!("Stopping backfill. Resume on next run.");
                    return Ok(());
                }
            };

            if resp.status().is_success() {
                let body: StockResponse = resp.json().await?;
                if let Some(bars) = body.results {
                    insert_stock_batch(
                        pool,
                        symbol_id,
                        &bars
                    )
                    .await?;
                    println!("saved stock table: {}-{}: symbol id: {}", start, end, symbol_id);
                }

                // mark job done
                update_download_jobs(pool, job.id).await?;
                println!(
                    "{} {} - {} DONE",
                    ticker.ticker,
                    start,
                    end
                );

            } else {
                println!(
                    "HTTP error {} for {}",
                    resp.status(),
                    ticker.ticker
                );
                return Ok(());
            }
        }
    }   
    println!("BACKFILL FINISHED");

    Ok(())
}



