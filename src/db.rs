use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::params;
use crate::models::{Trade, Direction, TradeStatus};

pub type DbPool = Pool<SqliteConnectionManager>;

pub fn init_pool(db_path: &str) -> DbPool {
    let manager = SqliteConnectionManager::file(db_path);
    let pool = Pool::new(manager).expect("Failed to create database pool");

    let conn = pool.get().expect("Failed to get connection from pool");
    conn.execute(
        "CREATE TABLE IF NOT EXISTS trades (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            symbol TEXT NOT NULL,
            timeframe TEXT NOT NULL,
            direction TEXT NOT NULL,
            entry_price REAL NOT NULL,
            stop_loss REAL NOT NULL,
            take_profit_1 REAL NOT NULL,
            take_profit_2 REAL,
            status TEXT NOT NULL,
            tp1_hit INTEGER NOT NULL DEFAULT 0,
            pnl REAL
        )",
        [],
    ).expect("Failed to create trades table");

    pool
}

pub fn insert_trade(pool: &DbPool, trade: &Trade) -> Result<(), rusqlite::Error> {
    let conn = pool.get().unwrap();
    conn.execute(
        "INSERT INTO trades (symbol, timeframe, direction, entry_price, stop_loss, take_profit_1, take_profit_2, status, tp1_hit)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            trade.symbol,
            trade.timeframe,
            trade.direction.as_str(),
            trade.entry_price,
            trade.stop_loss,
            trade.take_profit_1,
            trade.take_profit_2,
            trade.status.as_str(),
            if trade.tp1_hit { 1 } else { 0 }
        ],
    )?;
    Ok(())
}

pub fn get_open_trades(pool: &DbPool) -> Result<Vec<Trade>, rusqlite::Error> {
    let conn = pool.get().unwrap();
    let mut stmt = conn.prepare(
        "SELECT id, symbol, timeframe, direction, entry_price, stop_loss, take_profit_1, take_profit_2, status, tp1_hit, pnl
         FROM trades WHERE status = 'OPEN'"
    )?;

    let trade_iter = stmt.query_map([], |row| {
        let direction_str: String = row.get(3)?;
        let direction = if direction_str == "LONG" { Direction::Long } else { Direction::Short };

        let tp1_hit_int: i32 = row.get(9)?;

        Ok(Trade {
            id: row.get(0)?,
            symbol: row.get(1)?,
            timeframe: row.get(2)?,
            direction,
            entry_price: row.get(4)?,
            stop_loss: row.get(5)?,
            take_profit_1: row.get(6)?,
            take_profit_2: row.get(7)?,
            status: TradeStatus::Open,
            tp1_hit: tp1_hit_int == 1,
            pnl: row.get(10)?,
        })
    })?;

    let mut trades = Vec::new();
    for trade in trade_iter {
        trades.push(trade?);
    }
    Ok(trades)
}

pub fn update_trade(pool: &DbPool, trade: &Trade) -> Result<(), rusqlite::Error> {
    let conn = pool.get().unwrap();
    conn.execute(
        "UPDATE trades SET stop_loss = ?1, status = ?2, tp1_hit = ?3, pnl = ?4 WHERE id = ?5",
        params![
            trade.stop_loss,
            trade.status.as_str(),
            if trade.tp1_hit { 1 } else { 0 },
            trade.pnl,
            trade.id
        ],
    )?;
    Ok(())
}
