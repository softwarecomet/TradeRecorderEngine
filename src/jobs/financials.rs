
use crate::database::financials::*;
use crate::database::symbol::*;
use crate::models::financials::BalanceSheetResponse;
use crate::api::fetch_with_retry;
use crate::jobs::symbol::*;
use crate::models::financials::CashFlowResponse;
use crate::models::financials::IncomeStatementResponse;
use sqlx::PgPool;
use reqwest::Client;


pub async fn run_balance_sheet(
    pool: &PgPool,
    client: &Client,
    base_url: &str,
    api_key: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("BALANCE SHEET START");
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

    for ticker in symbols {
        let symbol_id = insert_symbol(pool, &ticker).await?;
        
        let url = format!("{}stocks/financials/v1/balance-sheets?tickers={}&limit=100000&sort=period_end.asc&apiKey={}"
                                , base_url, ticker.ticker, api_key);
        let resp = fetch_with_retry(client, &url).await.unwrap();
        if resp.status().is_success() {
            let body: BalanceSheetResponse = resp.json().await.unwrap();
            if let Some(balances) = body.results {    
                if let Err(e) = insert_balance_sheet(pool, symbol_id, &balances).await {
                    eprintln!("Failed to insert balance sheets for {}: {}", symbol_id, e);
                }            
                // insert_balance_sheet(pool,symbol_id, &balances).await;
            }
        }
    }   
    println!("BALANCE SHEET FINISHED");

    Ok(())
}

pub async fn run_cash_flow(
    pool: &PgPool,
    client: &Client,
    base_url: &str,
    api_key: &str,
) -> Result<(), Box<dyn std::error::Error>> {

    println!("CASH FLOW START");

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

    for ticker in symbols {
        let symbol_id = insert_symbol(pool, &ticker).await?;
        let url = format!("{}stocks/financials/v1/cash-flow-statements?tickers={}&limit=10000&sort=period_end.asc&apiKey={}"
                                , base_url, ticker.ticker, api_key);
        let resp = fetch_with_retry(client, &url).await.unwrap();
        if resp.status().is_success() {
            let body: CashFlowResponse = resp.json().await.unwrap();
            if let Some(cash_flows) = body.results {    
                if let Err(e) = insert_cashflow(pool, symbol_id, & cash_flows).await {
                    eprintln!("Failed to insert cash flows for {}: {}", symbol_id, e);
                }            
            }
        }
        
    }   
    println!("CASH FLOW FINISHED");

    Ok(())
}

pub async fn run_income_statement(
    pool: &PgPool,
    client: &Client,
    base_url: &str,
    api_key: &str,
) -> Result<(), Box<dyn std::error::Error>> {

    println!("INCOME STATEMENT START");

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

    for ticker in symbols {
        let symbol_id = insert_symbol(pool, &ticker).await?;        
        let url = format!("{}stocks/financials/v1/income-statements?tickers={}&limit=100000&sort=period_end.asc&apiKey={}"
                                , base_url, ticker.ticker, api_key);
        let resp = fetch_with_retry(client, &url).await.unwrap();
        if resp.status().is_success() {
            let body: IncomeStatementResponse = resp.json().await.unwrap();
            if let Some(income_statements) = body.results {    
                if let Err(e) = insert_income_statement(pool, symbol_id, & income_statements).await {
                    eprintln!("Failed to insert income statement for {}: {}", symbol_id, e);
                }            
            }
        }
    }   
    println!("INCOME STATEMENT FINISHED");

    Ok(())
}