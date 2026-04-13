-- Create users table first (referenced by other tables)
CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    email TEXT,
    role TEXT NOT NULL DEFAULT 'member' CHECK(role IN ('admin', 'member', 'guest')),
    is_active INTEGER DEFAULT 1,
    last_login TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Create trading_agents table (merged: contains both agent instance and config)
CREATE TABLE IF NOT EXISTS trading_agents (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    symbol TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'stopped',
    -- Configuration fields (merged from trading_agent_configs)
    description TEXT,
    architecture TEXT NOT NULL DEFAULT 'freqtrade' CHECK(architecture IN ('freqtrade', 'custom', 'other')),
    directory TEXT NOT NULL,
    parameters TEXT,
    env_vars TEXT,
    runtime TEXT,
    dependencies TEXT,
    -- Instance fields
    config TEXT,
    last_error TEXT,
    -- Metadata
    is_active INTEGER DEFAULT 1,
    created_by TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Create trade_records table
CREATE TABLE IF NOT EXISTS trade_records (
    id TEXT PRIMARY KEY,
    agent_id TEXT NOT NULL,
    symbol TEXT NOT NULL,
    side TEXT NOT NULL,
    price REAL NOT NULL,
    quantity REAL NOT NULL,
    fee REAL DEFAULT 0.0,
    pnl REAL DEFAULT 0.0,
    status TEXT NOT NULL DEFAULT 'filled',
    executed_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Create performance_metrics table
CREATE TABLE IF NOT EXISTS performance_metrics (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    agent_id TEXT NOT NULL,
    date TEXT NOT NULL,
    total_trades INTEGER DEFAULT 0,
    winning_trades INTEGER DEFAULT 0,
    losing_trades INTEGER DEFAULT 0,
    total_pnl REAL DEFAULT 0.0,
    win_rate REAL DEFAULT 0.0,
    max_drawdown REAL DEFAULT 0.0,
    sharpe_ratio REAL DEFAULT 0.0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(agent_id, date)
);

-- Index for users
CREATE INDEX IF NOT EXISTS idx_users_username ON users(username);
CREATE INDEX IF NOT EXISTS idx_users_role ON users(role);

-- Index for trading_agents
CREATE INDEX IF NOT EXISTS idx_trading_agents_architecture ON trading_agents(architecture);
CREATE INDEX IF NOT EXISTS idx_trading_agents_created_by ON trading_agents(created_by);
CREATE INDEX IF NOT EXISTS idx_trading_agents_status ON trading_agents(status);

-- Index for faster queries
CREATE INDEX IF NOT EXISTS idx_trade_records_agent_id ON trade_records(agent_id);
CREATE INDEX IF NOT EXISTS idx_trade_records_executed_at ON trade_records(executed_at);
CREATE INDEX IF NOT EXISTS idx_performance_metrics_agent_id ON performance_metrics(agent_id);
CREATE INDEX IF NOT EXISTS idx_performance_metrics_date ON performance_metrics(date);
