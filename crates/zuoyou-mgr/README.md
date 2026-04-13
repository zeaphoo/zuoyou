# Zuoyou Manager

Trading bot management dashboard built with Axum + React.

## Backend (Rust/Axum)

### Features
- Bot CRUD operations
- Trade history tracking
- Performance metrics
- Real-time dashboard data
- SQLite database with SQLx

### Running the Backend

```bash
cd crates/zuoyou-mgr
cargo run
```

The server will start on `http://localhost:3000`

### Environment Variables

- `DATABASE_URL`: SQLite database URL (default: `sqlite:zuoyou.db`)

## Frontend (React/Vite)

### Tech Stack
- React 18
- Vite 5
- Tailwind CSS + DaisyUI
- Zustand for state management
- React Router for navigation
- Axios for API calls

### Running the Frontend (Development)

```bash
cd crates/zuoyou-mgr/web
pnpm install
pnpm dev
```

The dev server will start on `http://localhost:5173` with API proxy to backend.

### Building for Production

```bash
cd crates/zuoyou-mgr/web
pnpm build
```

The built files will be in `web/dist` and served by the Axum backend.

## API Endpoints

### Dashboard
- `GET /api/dashboard` - Get complete dashboard data

### Bots
- `GET /api/bots` - List all bots
- `POST /api/bots` - Create a new bot
- `GET /api/bots/:id` - Get bot details
- `PUT /api/bots/:id` - Update bot
- `DELETE /api/bots/:id` - Delete bot

### Trades
- `GET /api/trades` - Get recent trades
- `GET /api/bots/:id/trades` - Get bot-specific trades
- `GET /api/bots/:id/performance` - Get bot performance metrics

## Database Schema

The database includes three main tables:
- `bot_states` - Bot configuration and status
- `trade_records` - Individual trade records
- `performance_metrics` - Daily performance statistics

Migrations are automatically applied on startup.
