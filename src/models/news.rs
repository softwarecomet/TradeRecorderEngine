
use serde::Deserialize;

#[derive(Deserialize)]
pub struct NewsResponse {
    pub results: Vec<NewsArticle>,
}

#[derive(Deserialize)]
pub struct NewsArticle {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub article_url: Option<String>,
    pub amp_url: Option<String>,
    pub image_url: Option<String>,
    pub author: Option<String>,
    pub published_utc: String,
    pub tickers: Vec<String>,
    pub keywords: Option<Vec<String>>,
    pub insights: Option<Vec<Insight>>,
    pub publisher: Publisher,
}

#[derive(Deserialize)]
pub struct Publisher {
    pub name: String,
    pub homepage_url: Option<String>,
    pub logo_url: Option<String>,
    pub favicon_url: Option<String>,
}

#[derive(Deserialize)]
pub struct Insight {
    pub ticker: String,
    pub sentiment: Option<String>,
    pub sentiment_reasoning: Option<String>,
}