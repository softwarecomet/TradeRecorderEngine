-- Add migration script here
ALTER TABLE corporate_actions
ALTER COLUMN cash_amount TYPE DOUBLE PRECISION;

ALTER TABLE corporate_actions
ALTER COLUMN split_ratio TYPE DOUBLE PRECISION;