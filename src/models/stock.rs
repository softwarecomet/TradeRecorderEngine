
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct StockResponse {
    pub results: Option<Vec<StockResult>>,
}

#[derive(Debug, Deserialize)]
pub struct StockResult {
    pub t: i64,
    pub o: f64,
    pub h: f64,
    pub l: f64,
    pub c: f64,
    pub v: f64,
    pub vw: Option<f64>,
    pub n: Option<i32>,
}