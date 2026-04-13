# Database Migrations

This directory contains reversible database migrations for zuoyou-mgr.

## Setup

### 1. Install sqlx-cli with SQLite support

```bash
cargo install sqlx-cli --no-default-features --features sqlite
```

### 2. Configure DATABASE_URL

Ensure you have a `.env` file in the `crates/zuoyou-mgr/` directory with:

```env
DATABASE_URL=sqlite:zuoyou.db
```

## Creating New Migrations

Use the `-r` flag to create reversible migrations with both `up` and `down` scripts:

```bash
sqlx migrate add -r <migration_name>
```

This will create two files:
- `<timestamp>_<migration_name>.up.sql` - Applied when migrating forward
- `<timestamp>_<migration_name>.down.sql` - Applied when reverting

## Running Migrations

### Apply all pending migrations (up)
```bash
sqlx migrate run
```

### Revert the last migration (down)
```bash
sqlx migrate revert
```

### Check migration status
```bash
sqlx migrate info
```

## Migration Structure

Each migration consists of:
- **up.sql**: Creates tables, indexes, and other database objects
- **down.sql**: Drops objects in reverse order to cleanly revert changes

Always ensure `down.sql` properly reverses all changes made in `up.sql`.
