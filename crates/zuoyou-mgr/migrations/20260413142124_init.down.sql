-- Drop indexes first
DROP INDEX IF EXISTS idx_performance_metrics_date;
DROP INDEX IF EXISTS idx_performance_metrics_agent_id;
DROP INDEX IF EXISTS idx_trade_records_executed_at;
DROP INDEX IF EXISTS idx_trade_records_agent_id;

DROP INDEX IF EXISTS idx_trading_agents_status;
DROP INDEX IF EXISTS idx_trading_agents_created_by;
DROP INDEX IF EXISTS idx_trading_agents_architecture;

DROP INDEX IF EXISTS idx_users_role;
DROP INDEX IF EXISTS idx_users_username;

-- Drop tables in reverse order (respecting dependencies)
DROP TABLE IF EXISTS performance_metrics;
DROP TABLE IF EXISTS trade_records;
DROP TABLE IF EXISTS trading_agents;
DROP TABLE IF EXISTS users;
