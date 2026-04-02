
use sqlx::{PgPool};
use crate::models::dividend::*;

pub async fn insert_dividends(
    pool: &PgPool,
    symbol_id: i32,
    dividends: &[Dividend],
) -> Result<(), sqlx::Error> {
    for dividend in dividends {
        sqlx::query!(
            r#"
            INSERT INTO corporate_actions
            (symbol_id,action_type,ex_date,declaration_date,record_date,payment_date,cash_amount,currency)
            VALUES ($1,'dividend',$2,$3,$4,$5,$6,$7)
            ON CONFLICT DO NOTHING
            "#,
            symbol_id,
            dividend.ex_dividend_date,
            dividend.declaration_date,
            dividend.record_date,
            dividend.pay_date,
            dividend.cash_amount,
            dividend.currency
        )
        .execute(pool)
        .await.unwrap();
    }
    
    Ok(())
}