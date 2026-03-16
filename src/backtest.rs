use crate::models::{Direction, TradeStatus, Trade};
use crate::api::BinanceClient;
use crate::strategy::{TradingStrategy, EmaStrategy, SmcStrategy};
use std::error::Error;

pub struct Backtester {
    client: BinanceClient,
    symbol: String,
    timeframe: String,
    limit: u32,
    strategy_type: String,
    risk_reward: f64,
}

impl Backtester {
    pub fn new(base_url: &str, symbol: &str, timeframe: &str, limit: u32, strategy_type: &str, risk_reward: f64) -> Self {
        Self {
            client: BinanceClient::new(base_url),
            symbol: symbol.to_string(),
            timeframe: timeframe.to_string(),
            limit,
            strategy_type: strategy_type.to_string(),
            risk_reward,
        }
    }

    pub async fn run(&self) -> Result<(), Box<dyn Error + Send + Sync>> {
        println!("Fetching {} candles for {} ({})...", self.limit, self.symbol, self.timeframe);
        let data = self.client.fetch_ohlcv(&self.symbol, &self.timeframe, self.limit).await?;

        if data.is_empty() {
            println!("No data fetched.");
            return Ok(());
        }

        println!("Applying strategy...");
        let signals = if self.strategy_type == "SMC" {
            let mut s = SmcStrategy::new(self.risk_reward);
            s.generate_signals(&data)
        } else {
            let mut s = EmaStrategy::new(self.risk_reward);
            s.generate_signals(&data)
        };

        println!("Simulating trades...");
        println!("Total raw signals generated: {}", signals.len());

        let mut trades: Vec<Trade> = Vec::new();
        let mut in_trade = false;
        let mut current_trade: Option<Trade> = None;
        let mut trade_id_counter = 1;

        for candle in &data {
            // Check exits
            if in_trade {
                if let Some(mut trade) = current_trade.take() {
                    let mut close_trade = false;
                    let mut final_exit_price = 0.0;

                    if trade.direction == Direction::Long {
                        if candle.low <= trade.stop_loss {
                            trade.status = TradeStatus::Lose;
                            final_exit_price = trade.stop_loss;
                            close_trade = true;
                        } else if let Some(tp2) = trade.take_profit_2 {
                            if candle.high >= tp2 {
                                trade.status = TradeStatus::Win;
                                final_exit_price = tp2;
                                close_trade = true;
                            }
                        }

                        // Check TP1
                        if !close_trade && !trade.tp1_hit && candle.high >= trade.take_profit_1 {
                            trade.tp1_hit = true;
                            trade.stop_loss = trade.entry_price; // Move SL to BE
                        }

                    } else {
                        // Short
                        if candle.high >= trade.stop_loss {
                            trade.status = TradeStatus::Lose;
                            final_exit_price = trade.stop_loss;
                            close_trade = true;
                        } else if let Some(tp2) = trade.take_profit_2 {
                            if candle.low <= tp2 {
                                trade.status = TradeStatus::Win;
                                final_exit_price = tp2;
                                close_trade = true;
                            }
                        }

                        // Check TP1
                        if !close_trade && !trade.tp1_hit && candle.low <= trade.take_profit_1 {
                            trade.tp1_hit = true;
                            trade.stop_loss = trade.entry_price; // Move SL to BE
                        }
                    }

                    if close_trade {
                        // Calculate PNL
                        let avg_exit_price = if trade.tp1_hit {
                            (trade.take_profit_1 + final_exit_price) / 2.0
                        } else {
                            final_exit_price
                        };

                        if trade.direction == Direction::Long {
                            trade.pnl = Some((avg_exit_price - trade.entry_price) / trade.entry_price);
                        } else {
                            trade.pnl = Some((trade.entry_price - avg_exit_price) / trade.entry_price);
                        }

                        trades.push(trade);
                        in_trade = false;
                    } else {
                        // Put trade back if not closed
                        current_trade = Some(trade);
                    }
                }
            }

            // Check entries
            if !in_trade {
                if let Some(signal) = signals.iter().find(|s| s.timestamp == candle.timestamp) {
                    current_trade = Some(Trade {
                        id: trade_id_counter,
                        symbol: self.symbol.clone(),
                        timeframe: self.timeframe.clone(),
                        direction: signal.direction.clone(),
                        entry_price: signal.entry_price,
                        stop_loss: signal.stop_loss,
                        take_profit_1: signal.tp1,
                        take_profit_2: signal.tp2,
                        status: TradeStatus::Open,
                        tp1_hit: false,
                        pnl: None,
                    });
                    trade_id_counter += 1;
                    in_trade = true;
                }
            }
        }

        let wins = trades.iter().filter(|t| matches!(t.status, TradeStatus::Win)).count();
        let losses = trades.iter().filter(|t| matches!(t.status, TradeStatus::Lose)).count();
        let total_pnl: f64 = trades.iter().map(|t| t.pnl.unwrap_or(0.0)).sum();

        println!("\n--- Backtest Results ({} {}) ---", self.symbol, self.timeframe);
        println!("Total Trades: {}", trades.len());
        println!("Wins: {}", wins);
        println!("Losses: {}", losses);

        let win_rate = if !trades.is_empty() {
            (wins as f64 / trades.len() as f64) * 100.0
        } else {
            0.0
        };

        println!("Win Rate: {:.2}%", win_rate);
        println!("Total Return (Uncompounded): {:.2}%", total_pnl * 100.0);

        Ok(())
    }
}
