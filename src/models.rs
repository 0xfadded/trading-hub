use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candle {
    pub timestamp: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Direction {
    Long,
    Short,
}

impl Direction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Direction::Long => "LONG",
            Direction::Short => "SHORT",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Signal {
    pub timestamp: i64,
    pub direction: Direction,
    pub entry_price: f64,
    pub stop_loss: f64,
    pub tp1: f64,
    pub tp2: Option<f64>,
}

#[derive(Debug, Clone)]
pub enum TradeStatus {
    Open,
    Win,
    Lose,
}

impl TradeStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TradeStatus::Open => "OPEN",
            TradeStatus::Win => "WIN",
            TradeStatus::Lose => "LOSE",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "OPEN" => TradeStatus::Open,
            "WIN" => TradeStatus::Win,
            "LOSE" => TradeStatus::Lose,
            _ => TradeStatus::Open,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Trade {
    pub id: i64,
    pub symbol: String,
    pub timeframe: String,
    pub direction: Direction,
    pub entry_price: f64,
    pub stop_loss: f64,
    pub take_profit_1: f64,
    pub take_profit_2: Option<f64>,
    pub status: TradeStatus,
    pub tp1_hit: bool,
    pub pnl: Option<f64>,
}
