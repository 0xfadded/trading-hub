use crate::models::{Candle, Direction, Signal};
use ta::indicators::{ExponentialMovingAverage, AverageTrueRange};
use ta::Next;
use ta::DataItem;

pub trait TradingStrategy {
    fn generate_signals(&mut self, data: &[Candle]) -> Vec<Signal>;
}

pub struct EmaStrategy {
    pub risk_reward: f64,
}

impl EmaStrategy {
    pub fn new(risk_reward: f64) -> Self {
        Self { risk_reward }
    }
}

impl TradingStrategy for EmaStrategy {
    fn generate_signals(&mut self, data: &[Candle]) -> Vec<Signal> {
        if data.len() < 22 {
            return vec![];
        }

        let mut signals = Vec::new();
        let mut ema_short = ExponentialMovingAverage::new(9).unwrap();
        let mut ema_long = ExponentialMovingAverage::new(21).unwrap();
        let mut atr_ind = AverageTrueRange::new(14).unwrap();

        let mut prev_short = 0.0;
        let mut prev_long = 0.0;

        for (i, candle) in data.iter().enumerate() {
            let current_short = ema_short.next(candle.close);
            let current_long = ema_long.next(candle.close);

            let data_item = DataItem::builder()
                .high(candle.high)
                .low(candle.low)
                .close(candle.close)
                .open(candle.open)
                .volume(candle.volume)
                .build()
                .unwrap();

            let atr = atr_ind.next(&data_item);

            if i > 21 {
                if current_short > current_long && prev_short <= prev_long {
                    // Bullish Crossover
                    let entry = candle.close;
                    let sl = entry - (atr * 1.5);
                    let risk = entry - sl;

                    if risk > 0.0 {
                        signals.push(Signal {
                            timestamp: candle.timestamp,
                            direction: Direction::Long,
                            entry_price: entry,
                            stop_loss: sl,
                            tp1: entry + (risk * self.risk_reward),
                            tp2: Some(entry + (risk * (self.risk_reward * 1.5))),
                        });
                    }
                } else if current_short < current_long && prev_short >= prev_long {
                    // Bearish Crossover
                    let entry = candle.close;
                    let sl = entry + (atr * 1.5);
                    let risk = sl - entry;

                    if risk > 0.0 {
                        signals.push(Signal {
                            timestamp: candle.timestamp,
                            direction: Direction::Short,
                            entry_price: entry,
                            stop_loss: sl,
                            tp1: entry - (risk * self.risk_reward),
                            tp2: Some(entry - (risk * (self.risk_reward * 1.5))),
                        });
                    }
                }
            }

            prev_short = current_short;
            prev_long = current_long;
        }

        signals
    }
}

pub struct SmcStrategy {
    pub risk_reward: f64,
}

impl SmcStrategy {
    pub fn new(risk_reward: f64) -> Self {
        Self { risk_reward }
    }
}

impl TradingStrategy for SmcStrategy {
    fn generate_signals(&mut self, data: &[Candle]) -> Vec<Signal> {
        let mut signals = Vec::new();
        if data.len() < 14 {
            return signals;
        }

        let mut atr_ind = AverageTrueRange::new(14).unwrap();
        let mut atrs = vec![0.0; data.len()];

        for (i, candle) in data.iter().enumerate() {
            let data_item = DataItem::builder()
                .high(candle.high)
                .low(candle.low)
                .close(candle.close)
                .open(candle.open)
                .volume(candle.volume)
                .build()
                .unwrap();

            atrs[i] = atr_ind.next(&data_item);
        }

        for i in 2..data.len() {
            let c3 = &data[i];
            let c2 = &data[i-1];
            let c1 = &data[i-2];

            // Bullish FVG
            if c3.low > c1.high && c3.close > c3.open {
                // Check if c2 was a down candle (Order Block)
                if c2.close < c2.open {
                    let entry = c2.high;
                    let sl = c2.low - (atrs[i] * 0.5);
                    let risk = entry - sl;

                    if risk > 0.0 {
                        signals.push(Signal {
                            timestamp: c3.timestamp,
                            direction: Direction::Long,
                            entry_price: entry,
                            stop_loss: sl,
                            tp1: entry + (risk * self.risk_reward),
                            tp2: Some(entry + (risk * (self.risk_reward * 1.5))),
                        });
                    }
                }
            }

            // Bearish FVG
            if c3.high < c1.low && c3.close < c3.open {
                // Check if c2 was an up candle (Order Block)
                if c2.close > c2.open {
                    let entry = c2.low;
                    let sl = c2.high + (atrs[i] * 0.5);
                    let risk = sl - entry;

                    if risk > 0.0 {
                        signals.push(Signal {
                            timestamp: c3.timestamp,
                            direction: Direction::Short,
                            entry_price: entry,
                            stop_loss: sl,
                            tp1: entry - (risk * self.risk_reward),
                            tp2: Some(entry - (risk * (self.risk_reward * 1.5))),
                        });
                    }
                }
            }
        }

        signals
    }
}
