use crate::models::symbol::*;
use sqlx::PgPool;
use reqwest::Client;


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





