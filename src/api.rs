use reqwest::{Client, StatusCode};
use tokio::time::{sleep, Duration};

pub async fn fetch_with_retry(client: &Client, url: &str) -> Result<reqwest::Response, reqwest::Error> {
    let mut attempts = 0;
    loop {
        let resp = client.get(url).send().await?;
        if resp.status() == StatusCode::TOO_MANY_REQUESTS {
            println!("Rate limit hit, sleeping...");
            sleep(Duration::from_secs(60)).await;
            attempts += 1;
            if attempts > 5 { return Ok(resp); }
            continue;
        }
        return Ok(resp);
    }
}