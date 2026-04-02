// Generated gRPC types and service trait
pub mod historic_data {
    tonic::include_proto!("historic_data");
}

use historic_data::historic_data_service_server::{HistoricDataService, HistoricDataServiceServer};
use historic_data::{
    BalanceSheetRow as ProtoBalanceSheetRow, CashFlowStatementRow as ProtoCashFlowRow,
    GetBalanceSheetsRequest, GetBalanceSheetsResponse, GetCashFlowStatementsRequest,
    GetCashFlowStatementsResponse, GetIncomeStatementsRequest, GetIncomeStatementsResponse,
    GetNewsRequest, GetNewsResponse, GetStockDataRequest, GetStockDataResponse, GetSymbolRequest,
    GetSymbolResponse, GetSymbolsRequest, GetSymbolsResponse,
    IncomeStatementRow as ProtoIncomeStatementRow, NewsArticle as ProtoNewsArticle,
    StockBar, Symbol,
};
use std::sync::Arc;
use tonic::{Request, Response, Status};
use chrono::{DateTime, NaiveDateTime, Utc};

use crate::database::{financials, news, stock, symbol};

/// Parses "YYYY-MM-DD" to UTC midnight. Returns Err on invalid format.
fn parse_date(s: &str) -> Result<DateTime<Utc>, chrono::ParseError> {
    let naive = chrono::NaiveDateTime::parse_from_str(&format!("{} 00:00:00", s), "%Y-%m-%d %H:%M:%S")?;
    Ok(DateTime::from_naive_utc_and_offset(naive, Utc))
}

/// gRPC service implementation backed by the database pool.
pub struct HistoricDataServiceImpl {
    pool: Arc<sqlx::PgPool>,
}

impl HistoricDataServiceImpl {
    pub fn new(pool: Arc<sqlx::PgPool>) -> Self {
        Self { pool }
    }

    pub fn into_server(self) -> HistoricDataServiceServer<Self> {
        HistoricDataServiceServer::new(self)
    }
}

#[tonic::async_trait]
impl HistoricDataService for HistoricDataServiceImpl {
    async fn get_symbols(
        &self,
        _request: Request<GetSymbolsRequest>,
    ) -> Result<Response<GetSymbolsResponse>, Status> {
        let rows = symbol::get_all_symbols(self.pool.as_ref())
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        let symbols: Vec<Symbol> = rows
            .into_iter()
            .map(|r| Symbol {
                id: r.id,
                ticker: r.ticker,
                name: r.name,
                active: r.active,
                cik: r.cik.unwrap_or_default(),
                composite_figi: r.composite_figi.unwrap_or_default(),
                share_class_figi: r.share_class_figi.unwrap_or_default(),
                currency_name: r.currency_name.unwrap_or_default(),
                locale: r.locale.unwrap_or_default(),
                market: r.market.unwrap_or_default(),
                primary_exchange: r.primary_exchange.unwrap_or_default(),
                r#type: r.type_.unwrap_or_default(),
                last_updated_utc: r
                    .last_updated_utc
                    .map(|t| t.to_rfc3339())
                    .unwrap_or_default(),
                created_at: r
                    .created_at
                    .map(|t| t.to_rfc3339())
                    .unwrap_or_default(),
            })
            .collect();

        Ok(Response::new(GetSymbolsResponse { symbols }))
    }

    async fn get_symbol(
        &self,
        request: Request<GetSymbolRequest>,
    ) -> Result<Response<GetSymbolResponse>, Status> {
        let req = request.into_inner();
        if req.ticker.is_empty() {
            return Err(Status::invalid_argument("ticker is required"));
        }
        let row = symbol::get_symbol_by_ticker(self.pool.as_ref(), &req.ticker)
            .await
            .map_err(|e| Status::internal(e.to_string()))?
            .ok_or_else(|| Status::not_found(format!("symbol '{}' not found", req.ticker)))?;

        let symbol = Symbol {
            id: row.id,
            ticker: row.ticker,
            name: row.name,
            active: row.active,
            cik: row.cik.unwrap_or_default(),
            composite_figi: row.composite_figi.unwrap_or_default(),
            share_class_figi: row.share_class_figi.unwrap_or_default(),
            currency_name: row.currency_name.unwrap_or_default(),
            locale: row.locale.unwrap_or_default(),
            market: row.market.unwrap_or_default(),
            primary_exchange: row.primary_exchange.unwrap_or_default(),
            r#type: row.type_.unwrap_or_default(),
            last_updated_utc: row
                .last_updated_utc
                .map(|t| t.to_rfc3339())
                .unwrap_or_default(),
            created_at: row
                .created_at
                .map(|t| t.to_rfc3339())
                .unwrap_or_default(),
        };

        Ok(Response::new(GetSymbolResponse {
            symbol: Some(symbol),
        }))
    }

    async fn get_stock_data(
        &self,
        request: Request<GetStockDataRequest>,
    ) -> Result<Response<GetStockDataResponse>, Status> {
        let req = request.into_inner();
        if req.ticker.is_empty() {
            return Err(Status::invalid_argument("ticker is required"));
        }
        if req.start_date.is_empty() || req.end_date.is_empty() {
            return Err(Status::invalid_argument("start_date and end_date are required"));
        }

        let start_date = NaiveDateTime::parse_from_str(&format!("{} 00:00:00", req.start_date), "%Y-%m-%d %H:%M:%S")
            .map_err(|_| Status::invalid_argument("start_date must be YYYY-MM-DD"))?;
        let end_date = NaiveDateTime::parse_from_str(&format!("{} 00:00:00", req.end_date), "%Y-%m-%d %H:%M:%S")
            .map_err(|_| Status::invalid_argument("end_date must be YYYY-MM-DD"))?;

        let start_utc = DateTime::<Utc>::from_naive_utc_and_offset(start_date, Utc);
        let end_utc = DateTime::<Utc>::from_naive_utc_and_offset(end_date, Utc);

        if start_utc > end_utc {
            return Err(Status::invalid_argument("start_date must be <= end_date"));
        }

        let rows = stock::get_stock_data(self.pool.as_ref(), &req.ticker, start_utc, end_utc)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        let bars: Vec<StockBar> = rows
            .into_iter()
            .map(|r| StockBar {
                ticker: r.ticker,
                time: r.time.to_rfc3339(),
                open: r.open,
                high: r.high,
                low: r.low,
                close: r.close,
                volume: r.volume,
                vwap: r.vwap,
                transactions: r.transactions,
            })
            .collect();

        Ok(Response::new(GetStockDataResponse { bars }))
    }

    async fn get_news(
        &self,
        request: Request<GetNewsRequest>,
    ) -> Result<Response<GetNewsResponse>, Status> {
        let req = request.into_inner();
        let ticker = if req.ticker.is_empty() {
            None
        } else {
            Some(req.ticker.as_str())
        };
        let start_utc = if req.start_date.is_empty() {
            None
        } else {
            Some(parse_date(&req.start_date).map_err(|_| Status::invalid_argument("start_date must be YYYY-MM-DD"))?)
        };
        let end_utc = if req.end_date.is_empty() {
            None
        } else {
            let midnight = parse_date(&req.end_date).map_err(|_| Status::invalid_argument("end_date must be YYYY-MM-DD"))?;
            Some(midnight + chrono::Duration::days(1) - chrono::Duration::seconds(1))
        };

        let rows = news::get_news(
            self.pool.as_ref(),
            ticker,
            start_utc,
            end_utc,
        )
        .await
        .map_err(|e| Status::internal(e.to_string()))?;

        let articles: Vec<ProtoNewsArticle> = rows
            .into_iter()
            .map(|r| ProtoNewsArticle {
                id: r.id,
                title: r.title,
                description: r.description.unwrap_or_default(),
                article_url: r.article_url.unwrap_or_default(),
                amp_url: r.amp_url.unwrap_or_default(),
                image_url: r.image_url.unwrap_or_default(),
                author: r.author.unwrap_or_default(),
                published_utc: r.published_utc.to_rfc3339(),
                publisher_name: r.publisher_name,
                tickers: r.tickers,
            })
            .collect();

        Ok(Response::new(GetNewsResponse { articles }))
    }

    async fn get_balance_sheets(
        &self,
        request: Request<GetBalanceSheetsRequest>,
    ) -> Result<Response<GetBalanceSheetsResponse>, Status> {
        let req = request.into_inner();
        if req.ticker.is_empty() {
            return Err(Status::invalid_argument("ticker is required"));
        }
        let rows = financials::get_balance_sheets(self.pool.as_ref(), &req.ticker)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        let rows: Vec<ProtoBalanceSheetRow> = rows
            .into_iter()
            .map(|r| ProtoBalanceSheetRow {
                ticker: r.ticker,
                period_end: r.period_end.to_string(),
                filing_date: r.filing_date.to_string(),
                fiscal_quarter: r.fiscal_quarter.map(i32::from),
                fiscal_year: r.fiscal_year,
                timeframe: r.timeframe.unwrap_or_default(),
                cash_and_equivalents: r.cash_and_equivalents,
                receivables: r.receivables,
                inventories: r.inventories,
                other_current_assets: r.other_current_assets,
                total_current_assets: r.total_current_assets,
                property_plant_equipment_net: r.property_plant_equipment_net,
                goodwill: r.goodwill,
                other_assets: r.other_assets,
                total_assets: r.total_assets,
                accounts_payable: r.accounts_payable,
                debt_current: r.debt_current,
                accrued_and_other_current_liabilities: r.accrued_and_other_current_liabilities,
                total_current_liabilities: r.total_current_liabilities,
                long_term_debt_and_capital_lease_obligations: r.long_term_debt_and_capital_lease_obligations,
                other_noncurrent_liabilities: r.other_noncurrent_liabilities,
                total_liabilities: r.total_liabilities,
                common_stock: r.common_stock,
                retained_earnings_deficit: r.retained_earnings_deficit,
                total_equity: r.total_equity,
                total_liabilities_and_equity: r.total_liabilities_and_equity,
            })
            .collect();

        Ok(Response::new(GetBalanceSheetsResponse { rows }))
    }

    async fn get_income_statements(
        &self,
        request: Request<GetIncomeStatementsRequest>,
    ) -> Result<Response<GetIncomeStatementsResponse>, Status> {
        let req = request.into_inner();
        if req.ticker.is_empty() {
            return Err(Status::invalid_argument("ticker is required"));
        }
        let rows = financials::get_income_statements(self.pool.as_ref(), &req.ticker)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        let rows: Vec<ProtoIncomeStatementRow> = rows
            .into_iter()
            .map(|r| ProtoIncomeStatementRow {
                ticker: r.ticker,
                period_end: r.period_end.to_string(),
                filing_date: r.filing_date.to_string(),
                fiscal_quarter: r.fiscal_quarter.map(i32::from),
                fiscal_year: r.fiscal_year,
                timeframe: r.timeframe.unwrap_or_default(),
                revenue: r.revenue,
                cost_of_revenue: r.cost_of_revenue,
                gross_profit: r.gross_profit,
                total_operating_expenses: r.total_operating_expenses,
                operating_income: r.operating_income,
                net_income_loss_attributable_common_shareholders: r.net_income_loss_attributable_common_shareholders,
                basic_earnings_per_share: r.basic_earnings_per_share,
                diluted_earnings_per_share: r.diluted_earnings_per_share,
                ebitda: r.ebitda,
            })
            .collect();

        Ok(Response::new(GetIncomeStatementsResponse { rows }))
    }

    async fn get_cash_flow_statements(
        &self,
        request: Request<GetCashFlowStatementsRequest>,
    ) -> Result<Response<GetCashFlowStatementsResponse>, Status> {
        let req = request.into_inner();
        if req.ticker.is_empty() {
            return Err(Status::invalid_argument("ticker is required"));
        }
        let rows = financials::get_cash_flow_statements(self.pool.as_ref(), &req.ticker)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        let rows: Vec<ProtoCashFlowRow> = rows
            .into_iter()
            .map(|r| ProtoCashFlowRow {
                ticker: r.ticker,
                period_end: r.period_end.to_string(),
                filing_date: r.filing_date.to_string(),
                fiscal_quarter: r.fiscal_quarter.map(i32::from),
                fiscal_year: r.fiscal_year,
                timeframe: r.timeframe.unwrap_or_default(),
                net_income: r.net_income,
                net_cash_from_operating_activities: r.net_cash_from_operating_activities,
                net_cash_from_investing_activities: r.net_cash_from_investing_activities,
                net_cash_from_financing_activities: r.net_cash_from_financing_activities,
                change_in_cash_and_equivalents: r.change_in_cash_and_equivalents,
            })
            .collect();

        Ok(Response::new(GetCashFlowStatementsResponse { rows }))
    }
}
