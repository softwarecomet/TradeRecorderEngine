-- Add migration script here
CREATE OR REPLACE VIEW stocks_adjusted AS
SELECT
    s.symbol_id,
    s.time,

    s.open  * adj.factor AS open,
    s.high  * adj.factor AS high,
    s.low   * adj.factor AS low,
    s.close * adj.factor AS close,

    s.volume,
    s.vwap,
    s.transactions

FROM stocks s

LEFT JOIN LATERAL (
    SELECT
        COALESCE(
            EXP(
                SUM(
                    LN(
                        CASE
                            WHEN c.action_type = 'dividend'
                                THEN (s.close - c.cash_amount) / s.close
                            WHEN c.action_type = 'split'
                                THEN 1 / c.split_ratio
                            ELSE 1
                        END
                    )
                )
            ),
            1
        ) AS factor
    FROM corporate_actions c
    WHERE
        c.symbol_id = s.symbol_id
        AND c.ex_date::date > s.time::date
) adj ON TRUE;
