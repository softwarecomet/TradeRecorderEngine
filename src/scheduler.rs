use tokio_cron_scheduler::{Job, JobScheduler};
use std::sync::Arc;
use sqlx::PgPool;
use reqwest::Client;
use crate::jobs::daily_stock::*;
use crate::jobs::dividend::*;

pub async fn start_scheduler(
    pool: Arc<PgPool>,
    client: Arc<Client>,
    base_url: String,
    api_key: String
) -> Result<(), Box<dyn std::error::Error>> {
    let mut sched = JobScheduler::new().await?;

    let pool_clone = pool.clone();
    let client_clone = client.clone();
    let base_url_clone = base_url.clone();
    let api_key_clone = api_key.clone();

    let job = Job::new_async(
        "0 10 16 * * Mon-Fri",
        move |_uuid, _l| {
            let pool = pool_clone.clone();
            let client = client_clone.clone();
            let base_url = base_url_clone.clone();
            let api_key = api_key_clone.clone();
            Box::pin(async move {
                println!("Running scheduled job");
                run_daily_update(&pool, &client, &base_url, &api_key).await;
                run_dividend_update(&pool, &client, &base_url, &api_key).await;
            })
        }
    )?;

    sched.add(job).await?;
    sched.start().await?;
    Ok(())
}