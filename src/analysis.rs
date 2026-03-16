use crate::models::Candle;

pub struct AdvancedAnalyzer {
    pub pivot_lookback: usize,
    pub pivot_lookforward: usize,
}

impl AdvancedAnalyzer {
    pub fn new() -> Self {
        Self {
            pivot_lookback: 5,
            pivot_lookforward: 5,
        }
    }

    pub fn detect_wyckoff(&self, data: &[Candle]) -> String {
        if data.len() < 100 {
            return "Insufficient data for Wyckoff.".to_string();
        }

        let recent = &data[data.len() - 100..];

        let mut highest_high = 0.0;
        let mut lowest_low = f64::MAX;
        let mut sum = 0.0;

        for c in recent {
            if c.high > highest_high { highest_high = c.high; }
            if c.low < lowest_low { lowest_low = c.low; }
            sum += c.close;
        }

        let mean = sum / 100.0;
        let price_range = highest_high - lowest_low;

        let mut variance = 0.0;
        for c in recent {
            variance += (c.close - mean).powi(2);
        }
        variance /= 100.0;
        let std_dev = variance.sqrt();

        let is_ranging = (std_dev / mean) < 0.05;

        if is_ranging {
            let very_recent = &recent[90..];
            let mut vr_low = f64::MAX;
            let mut vr_high = 0.0;

            for c in very_recent {
                if c.low < vr_low { vr_low = c.low; }
                if c.high > vr_high { vr_high = c.high; }
            }

            let last_close = very_recent.last().unwrap().close;

            if vr_low <= lowest_low && last_close > lowest_low + (price_range * 0.1) {
                return "Potential Wyckoff Accumulation (Spring detected)".to_string();
            }

            if vr_high >= highest_high && last_close < highest_high - (price_range * 0.1) {
                return "Potential Wyckoff Distribution (Upthrust detected)".to_string();
            }

            return "Potential Wyckoff Phase (Sideways/Building Cause)".to_string();
        }

        "No clear Wyckoff phase (Trending market)".to_string()
    }

    pub fn detect_elliott_wave(&self, data: &[Candle]) -> String {
        let mut pivots = Vec::new();
        let total = data.len();

        if total < self.pivot_lookback + self.pivot_lookforward {
            return "Insufficient data for Elliott Wave.".to_string();
        }

        for i in self.pivot_lookback..(total - self.pivot_lookforward) {
            let mut is_high = true;
            let mut is_low = true;
            let current_high = data[i].high;
            let current_low = data[i].low;

            for j in 1..=self.pivot_lookback {
                if data[i - j].high > current_high { is_high = false; }
                if data[i - j].low < current_low { is_low = false; }
            }

            for j in 1..=self.pivot_lookforward {
                if data[i + j].high > current_high { is_high = false; }
                if data[i + j].low < current_low { is_low = false; }
            }

            if is_high {
                pivots.push(("high", current_high));
            } else if is_low {
                pivots.push(("low", current_low));
            }
        }

        if pivots.len() < 6 {
            return "Insufficient pivots for Elliott Wave analysis.".to_string();
        }

        let recent = &pivots[pivots.len() - 6..];

        // Bullish Check
        if recent[0].0 == "low" && recent[1].0 == "high" &&
           recent[2].0 == "low" && recent[3].0 == "high" &&
           recent[4].0 == "low" && recent[5].0 == "high" {

            let p0 = recent[0].1;
            let p1 = recent[1].1;
            let p2 = recent[2].1;
            let p3 = recent[3].1;
            let p4 = recent[4].1;
            let p5 = recent[5].1;

            let w1 = p1 - p0;
            let w3 = p3 - p2;
            let w5 = p5 - p4;

            let rule1 = p2 > p0;
            let rule2 = w3 > w1 || w3 > w5;
            let rule3 = p4 > p1;

            if rule1 && rule2 && rule3 {
                return "Bullish 5-Wave Motive Detected".to_string();
            }
        }

        // Bearish Check
        if recent[0].0 == "high" && recent[1].0 == "low" &&
           recent[2].0 == "high" && recent[3].0 == "low" &&
           recent[4].0 == "high" && recent[5].0 == "low" {

            let p0 = recent[0].1;
            let p1 = recent[1].1;
            let p2 = recent[2].1;
            let p3 = recent[3].1;
            let p4 = recent[4].1;
            let p5 = recent[5].1;

            let w1 = p0 - p1;
            let w3 = p2 - p3;
            let w5 = p4 - p5;

            let rule1 = p2 < p0;
            let rule2 = w3 > w1 || w3 > w5;
            let rule3 = p4 < p1;

            if rule1 && rule2 && rule3 {
                return "Bearish 5-Wave Motive Detected".to_string();
            }
        }

        "No clear Elliott Wave pattern.".to_string()
    }
}
