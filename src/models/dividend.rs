
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct DividendResponse {
    pub results: Option<Vec<Dividend>>,
}

#[derive(Debug, Deserialize)]
pub struct Dividend {
    pub ex_dividend_date: String,
    pub declaration_date: Option<String>,
    pub record_date: Option<String>,
    pub pay_date: Option<String>,
    pub cash_amount: f64,
    pub currency: Option<String>,
}