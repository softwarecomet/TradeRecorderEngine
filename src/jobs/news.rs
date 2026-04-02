use crate::database::news::*;
use crate::database::symbol::*;
use crate::models::symbol::*;
use crate::models::news::*;
use crate::api::fetch_with_retry;
use reqwest::StatusCode;
use sqlx::PgPool;
use reqwest::Client;
use futures::stream::{self, StreamExt};
use chrono::{Datelike, Utc};

pub async fn run_news(
    pool: &PgPool,
    client: &Client,
    base_url: &str,
    api_key: &str,
) -> Result<(), Box<dyn std::error::Error>> {

    println!("NEWS START");

    let url = format!("{}v3/reference/tickers?market=stocks&active=true&limit=1000&apiKey={}", base_url, api_key);
    let symbols: SymbolResponse = client.get(&url).send().await?.json().await?;

    let current_year = Utc::now().year();
    // let ranges = crate::utils::DateRangeGenerator::new(current_year-5, current_year).generate_monthly_ranges();
    let five_ranges = crate::utils::DateRangeGenerator::new(current_year-5, current_year).generate_five_month_ranges();
    stream::iter(&symbols.results)
        .for_each_concurrent(5, |ticker| async move {
            println!("Processing {}", ticker.ticker);
        })
        .await;

    for ticker in symbols.results {        
        let symbol_id = insert_symbol(pool, &ticker).await?;
        for (start,end) in &five_ranges {
            println!("{} {} - {}", ticker.ticker, start, end);
            let news_url = format!("{}/reference/news?ticker={}&published_utc.gte=2{}&published_utc.lte={}&limit=1000&apiKey={}", 
                                   base_url, ticker.ticker, start, end, api_key);
            let resp = fetch_with_retry(client, &news_url).await?;
            if resp.status().is_success() {
                let body: NewsResponse = resp.json().await?;
                let news_articles = body.results;
                if !news_articles.is_empty() {
                    for news_article in news_articles {
                        //insert publisher table
                        let publish_id = insert_publisher(
                            pool, 
                            &news_article.publisher
                        ).await?;
                        //insert news table
                        insert_news(
                            pool, 
                            &news_article, 
                            publish_id
                        ).await?;
                        //insert news_symbol table
                        insert_news_symbol(
                            pool, 
                            &news_article.id, 
                            symbol_id
                        ).await?;
                        //insert key_word table
                        for key_word in news_article.keywords{
                            insert_keywords(pool, &news_article.id, &key_word).await?;
                        }  

                        if let Some(insights) = news_article.insights.as_ref() {
                            for insight in insights {
                                //insert insight table
                                insert_insight(
                                    pool,
                                    &news_article.id,
                                    symbol_id,
                                    &insight.sentiment,
                                    &insight.sentiment_reasoning
                                ).await?;
                            }
                        }          
                    }                    
                }
            } else if resp.status() == StatusCode::FORBIDDEN{
                println!("stock error: {}", resp.status());
            }
        }
    }

    Ok(())
}