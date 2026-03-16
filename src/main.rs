pub mod models;
pub mod config;
pub mod db;
pub mod api;
pub mod strategy;
pub mod analysis;
pub mod visualizer;
pub mod backtest;

use chrono::{Utc, Timelike};
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use crate::config::Config;
use crate::api::{BinanceClient, TelegramClient};
use crate::db::{init_pool, get_open_trades, insert_trade, update_trade};
use crate::strategy::{TradingStrategy, EmaStrategy, SmcStrategy};
use crate::analysis::AdvancedAnalyzer;
use crate::visualizer::Visualizer;
use crate::models::{Trade, TradeStatus, Direction};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let args: Vec<String> = std::env::args().collect();
    let config = Arc::new(Config::new());

    if args.contains(&"--backtest".to_string()) {
        println!("Running Backtest...");
        // TODO: Pass actual dependencies inside
        let bt = backtest::Backtester::new(
            &config.binance_base_url,
            &config.trading_symbol,
            &config.timeframe,
            5000,
            &config.strategy_type,
            config.risk_reward_ratio,
        );
        bt.run().await?;
        return Ok(());
    }

    println!("Starting Multi-Threaded Trading Bot...");
    println!("Strategy: {}", config.strategy_type);

    let pool = init_pool(&config.database_path);
    let pool_arc = Arc::new(pool);
    let binance = Arc::new(BinanceClient::new(&config.binance_base_url));
    let telegram = Arc::new(TelegramClient::new(&config.telegram_bot_token, &config.telegram_chat_id, config.mock_mode));
    let visualizer = Arc::new(Visualizer::new("charts"));
    let analyzer = Arc::new(AdvancedAnalyzer::new());

    // Task 1: Check Live Signals
    let c1 = config.clone();
    let p1 = pool_arc.clone();
    let b1 = binance.clone();
    let t1 = telegram.clone();
    let v1 = visualizer.clone();
    let t1_handle = tokio::spawn(async move {
        let mut last_signal_time = 0;

        loop {
            // println!("Checking for new signals...");
            match b1.fetch_ohlcv(&c1.trading_symbol, &c1.timeframe, 100).await {
                Ok(data) => {
                    let signals = if c1.strategy_type == "SMC" {
                        SmcStrategy::new(c1.risk_reward_ratio).generate_signals(&data)
                    } else {
                        EmaStrategy::new(c1.risk_reward_ratio).generate_signals(&data)
                    };

                    if let Some(signal) = signals.last() {
                        if signal.timestamp != last_signal_time {
                            last_signal_time = signal.timestamp;

                            let trade = Trade {
                                id: 0,
                                symbol: c1.trading_symbol.clone(),
                                timeframe: c1.timeframe.clone(),
                                direction: signal.direction.clone(),
                                entry_price: signal.entry_price,
                                stop_loss: signal.stop_loss,
                                take_profit_1: signal.tp1,
                                take_profit_2: signal.tp2,
                                status: TradeStatus::Open,
                                tp1_hit: false,
                                pnl: None,
                            };

                            if let Err(e) = insert_trade(&p1, &trade) {
                                println!("DB Insert Error: {}", e);
                            }

                            let msg = format!(
                                "🚨 *NEW SIGNAL* 🚨\n\nSymbol: {}\nDirection: {}\nEntry: {:.2}\nSL: {:.2}\nTP1: {:.2}\nTP2: {:?}",
                                trade.symbol, trade.direction.as_str(), trade.entry_price, trade.stop_loss, trade.take_profit_1, trade.take_profit_2
                            );
                            let _ = t1.send_message(&msg).await;

                            // Generate and send chart
                            if let Ok(chart_path) = v1.generate_trade_chart(
                                &data,
                                &trade.symbol,
                                &trade.timeframe,
                                &trade.direction,
                                trade.entry_price,
                                trade.stop_loss,
                                trade.take_profit_1,
                                trade.take_profit_2,
                            ) {
                                let _ = t1.send_image(&chart_path, &format!("{} Setup", trade.direction.as_str())).await;
                            }
                        }
                    }
                }
                Err(e) => println!("Error fetching OHLCV: {}", e),
            }
            sleep(Duration::from_secs(300)).await; // 5 min interval
        }
    });

    // Task 2: Update Open Trades
    let c2 = config.clone();
    let p2 = pool_arc.clone();
    let b2 = binance.clone();
    let t2 = telegram.clone();
    let t2_handle = tokio::spawn(async move {
        loop {
            // println!("Updating open trades...");
            if let Ok(mut open_trades) = get_open_trades(&p2) {
                if !open_trades.is_empty() {
                    if let Ok(current_price) = b2.fetch_current_price(&c2.trading_symbol).await {
                        for trade in open_trades.iter_mut() {
                            let mut close_trade = false;
                            let mut final_exit = 0.0;
                            let mut status = TradeStatus::Open;

                            if trade.direction == Direction::Long {
                                if current_price <= trade.stop_loss {
                                    close_trade = true;
                                    status = TradeStatus::Lose;
                                    final_exit = trade.stop_loss;
                                } else if let Some(tp2) = trade.take_profit_2 {
                                    if current_price >= tp2 {
                                        close_trade = true;
                                        status = TradeStatus::Win;
                                        final_exit = tp2;
                                    }
                                }

                                if !close_trade && !trade.tp1_hit && current_price >= trade.take_profit_1 {
                                    trade.tp1_hit = true;
                                    trade.stop_loss = trade.entry_price;
                                    let _ = update_trade(&p2, trade);
                                    let msg = format!("🟢 *PARTIAL TP1 HIT* 🟢\nSymbol: {}\nMoved SL to Entry: {:.2}", trade.symbol, trade.entry_price);
                                    let _ = t2.send_message(&msg).await;
                                }
                            } else {
                                if current_price >= trade.stop_loss {
                                    close_trade = true;
                                    status = TradeStatus::Lose;
                                    final_exit = trade.stop_loss;
                                } else if let Some(tp2) = trade.take_profit_2 {
                                    if current_price <= tp2 {
                                        close_trade = true;
                                        status = TradeStatus::Win;
                                        final_exit = tp2;
                                    }
                                }

                                if !close_trade && !trade.tp1_hit && current_price <= trade.take_profit_1 {
                                    trade.tp1_hit = true;
                                    trade.stop_loss = trade.entry_price;
                                    let _ = update_trade(&p2, trade);
                                    let msg = format!("🟢 *PARTIAL TP1 HIT* 🟢\nSymbol: {}\nMoved SL to Entry: {:.2}", trade.symbol, trade.entry_price);
                                    let _ = t2.send_message(&msg).await;
                                }
                            }

                            if close_trade {
                                let avg_exit = if trade.tp1_hit {
                                    (trade.take_profit_1 + final_exit) / 2.0
                                } else {
                                    final_exit
                                };

                                let pnl = if trade.direction == Direction::Long {
                                    (avg_exit - trade.entry_price) / trade.entry_price
                                } else {
                                    (trade.entry_price - avg_exit) / trade.entry_price
                                };

                                trade.status = status.clone();
                                trade.pnl = Some(pnl);
                                let _ = update_trade(&p2, trade);

                                let emoji = if matches!(status, TradeStatus::Win) { "✅" } else { "❌" };
                                let msg = format!("{} *TRADE CLOSED* {}\n\nSymbol: {}\nStatus: {}\nExit: {:.2}\nPNL: {:.2}%",
                                    emoji, emoji, trade.symbol, trade.status.as_str(), final_exit, pnl * 100.0);
                                let _ = t2.send_message(&msg).await;
                            }
                        }
                    }
                }
            }
            sleep(Duration::from_secs(60)).await; // Check every 60s
        }
    });

    // Task 3: 4H UTC Trend Analysis
    let c3 = config.clone();
    let b3 = binance.clone();
    let t3 = telegram.clone();
    let v3 = visualizer.clone();
    let a3 = analyzer.clone();
    let t3_handle = tokio::spawn(async move {
        // Run once on startup for debugging/testing
        if c3.mock_mode {
            let _ = run_trend_analysis(&c3, &b3, &t3, &v3, &a3).await;
        }

        loop {
            let now = Utc::now();
            let hours = now.hour();
            let minutes = now.minute();
            let seconds = now.second();

            // Check if it's precisely 00:00, 04:00, 08:00, 12:00, 16:00, 20:00 UTC
            if hours % 4 == 0 && minutes == 0 && seconds < 5 { // 5s buffer
                let _ = run_trend_analysis(&c3, &b3, &t3, &v3, &a3).await;
                // Sleep for 1 hour to prevent re-triggering during the 0th minute
                sleep(Duration::from_secs(3600)).await;
            } else {
                sleep(Duration::from_secs(1)).await;
            }
        }
    });

    if args.contains(&"--test".to_string()) {
        println!("Test mode completed. Shutting down.");
        // Give tokio tasks a second to spawn and print something
        sleep(Duration::from_secs(2)).await;
        return Ok(());
    }

    let _ = tokio::try_join!(t1_handle, t2_handle, t3_handle)?;
    Ok(())
}

async fn run_trend_analysis(
    config: &Config,
    binance: &BinanceClient,
    telegram: &TelegramClient,
    visualizer: &Visualizer,
    analyzer: &AdvancedAnalyzer,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("Running Trend Analysis for {}...", config.trading_symbol);

    let timeframes = vec!["1h", "4h", "1d", "1w"];
    let mut msg = format!("📊 *Trend Analysis for {}*\n\n", config.trading_symbol);

    let mut last_df = None;

    for tf in timeframes {
        if let Ok(data) = binance.fetch_ohlcv(&config.trading_symbol, tf, 100).await {
            if !data.is_empty() {
                let close = data.last().unwrap().close;
                let wyckoff = analyzer.detect_wyckoff(&data);
                let elliott = analyzer.detect_elliott_wave(&data);

                msg.push_str(&format!("*{}:*\n", tf.to_uppercase()));
                msg.push_str(&format!("  Close: {:.2}\n", close));
                msg.push_str(&format!("  Wyckoff: {}\n", wyckoff));
                msg.push_str(&format!("  Elliott: {}\n\n", elliott));

                if tf == "4h" {
                    last_df = Some(data);
                }
            }
        }
    }

    let _ = telegram.send_message(&msg).await;

    if let Some(df) = last_df {
        if let Ok(chart_path) = visualizer.generate_trend_chart(&df, &config.trading_symbol) {
            let _ = telegram.send_image(&chart_path, &format!("Overall Trend Overview for {}", config.trading_symbol)).await;
        }
    }

    Ok(())
}
