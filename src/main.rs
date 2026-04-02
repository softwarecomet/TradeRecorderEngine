mod config;
mod database;
mod grpc;
mod models;
mod api;
mod utils;
mod scheduler;
mod jobs;

use config::AppConfig;
use database::symbol::init_pool;
use std::sync::Arc;
use reqwest::Client;

use jobs::historic_stock::*;
use jobs::news::*;
use jobs::daily_stock::*;
use jobs::dividend::*;
use crate::jobs::financials::{run_balance_sheet, run_income_statement, run_cash_flow};

async fn run_grpc_server(
    pool: Arc<sqlx::PgPool>,
    addr: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let addr = addr.parse()?;
    let service = grpc::HistoricDataServiceImpl::new(pool).into_server();
    tonic::transport::Server::builder()
        .add_service(service)
        .serve(addr)
        .await?;
    Ok(())
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = AppConfig::from_env();
    let pool = Arc::new(init_pool(&config.database_url).await);
    let client = Arc::new(Client::new());

    let mode = std::env::args().nth(1).unwrap_or("backfill".to_string());

    match mode.as_str() {
        "backfill" => run_backfill(&pool, &client, &config.base_url, &config.api_key).await?,
        "news" => run_news(&pool, &client, &config.base_url, &config.api_key).await?,
        "daily" => run_daily_update(&pool, &client, &config.base_url, &config.api_key).await,
        "balance" => run_balance_sheet(&pool, &client, &config.base_url, &config.api_key).await?,
        "income" => run_income_statement(&pool, &client, &config.base_url, &config.api_key).await?,
        "cash" => run_cash_flow(&pool, &client, &config.base_url, &config.api_key).await?,

        "dividends" => scheduler::start_scheduler(pool, client, config.base_url, config.api_key).await?,//it should be done after saving dividen 
        "adjust_price"=> get_adjusted_prices(&pool, 1).await?,//The function that get diviended price
        "grpc" => run_grpc_server(pool, &config.grpc_listen_addr).await?,
        _ => println!("Unknown mode"),
    }
    Ok(())
}