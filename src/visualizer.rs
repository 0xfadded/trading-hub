use plotters::prelude::*;
use std::error::Error;
use std::fs;
use crate::models::{Candle, Direction};
use chrono::{Utc, TimeZone};

pub struct Visualizer {
    pub output_dir: String,
}

impl Visualizer {
    pub fn new(output_dir: &str) -> Self {
        fs::create_dir_all(output_dir).ok();
        Self {
            output_dir: output_dir.to_string(),
        }
    }

    pub fn generate_trade_chart(
        &self,
        data: &[Candle],
        symbol: &str,
        timeframe: &str,
        direction: &Direction,
        entry: f64,
        sl: f64,
        tp1: f64,
        tp2: Option<f64>,
    ) -> Result<String, Box<dyn Error + Send + Sync>> {
        if data.is_empty() {
            return Err("No data provided to visualizer".into());
        }

        // Limit to last 100 candles for chart clarity
        let plot_data = if data.len() > 100 {
            &data[data.len() - 100..]
        } else {
            data
        };

        let filename = format!("{}/{}_setup.png", self.output_dir, symbol.replace("/", "_"));
        {
            let root = BitMapBackend::new(&filename, (1280, 720)).into_drawing_area();
            root.fill(&WHITE)?;

            let mut min_price = f64::MAX;
            let mut max_price = f64::MIN;
            let min_time = Utc.timestamp_millis_opt(plot_data.first().unwrap().timestamp).unwrap();
            let max_time = Utc.timestamp_millis_opt(plot_data.last().unwrap().timestamp).unwrap();

            for c in plot_data {
                if c.low < min_price { min_price = c.low; }
                if c.high > max_price { max_price = c.high; }
            }

            // Add padding for lines
            let padding = (max_price - min_price) * 0.1;
            let p_max = (max_price + padding).max(entry).max(tp1).max(sl).max(tp2.unwrap_or(tp1));
            let p_min = (min_price - padding).min(entry).min(tp1).min(sl).min(tp2.unwrap_or(tp1));

            let title = format!("{} {} Setup ({})", symbol, timeframe, direction.as_str());

            let mut chart = ChartBuilder::on(&root)
                .caption(title, ("sans-serif", 30).into_font())
                .margin(20)
                .x_label_area_size(40)
                .y_label_area_size(60)
                .build_cartesian_2d(min_time..max_time, p_min..p_max)?;

            chart.configure_mesh().draw()?;

            // Draw candlesticks
            chart.draw_series(plot_data.iter().map(|c| {
                let dt = Utc.timestamp_millis_opt(c.timestamp).unwrap();
                CandleStick::new(dt, c.open, c.high, c.low, c.close, GREEN.filled(), RED.filled(), 5)
            }))?;

            // Draw Lines
            // Entry
            chart.draw_series(LineSeries::new(
                vec![(min_time, entry), (max_time, entry)],
                BLUE.stroke_width(2),
            ))?;

            // SL
            chart.draw_series(LineSeries::new(
                vec![(min_time, sl), (max_time, sl)],
                RED.stroke_width(2),
            ))?;

            // TP1
            chart.draw_series(LineSeries::new(
                vec![(min_time, tp1), (max_time, tp1)],
                GREEN.stroke_width(2),
            ))?;

            // TP2
            if let Some(tp2_val) = tp2 {
                chart.draw_series(LineSeries::new(
                    vec![(min_time, tp2_val), (max_time, tp2_val)],
                    MAGENTA.stroke_width(2),
                ))?;
            }

            root.present()?;
        }
        Ok(filename)
    }

    pub fn generate_trend_chart(&self, data: &[Candle], symbol: &str) -> Result<String, Box<dyn Error + Send + Sync>> {
        if data.is_empty() {
            return Err("No data".into());
        }

        let plot_data = if data.len() > 100 {
            &data[data.len() - 100..]
        } else {
            data
        };

        let filename = format!("{}/{}_trend.png", self.output_dir, symbol.replace("/", "_"));
        {
            let root = BitMapBackend::new(&filename, (1280, 720)).into_drawing_area();
            root.fill(&WHITE)?;

            let mut min_price = f64::MAX;
            let mut max_price = f64::MIN;
            let min_time = Utc.timestamp_millis_opt(plot_data.first().unwrap().timestamp).unwrap();
            let max_time = Utc.timestamp_millis_opt(plot_data.last().unwrap().timestamp).unwrap();

            for c in plot_data {
                if c.low < min_price { min_price = c.low; }
                if c.high > max_price { max_price = c.high; }
            }

            let mut chart = ChartBuilder::on(&root)
                .caption(format!("{} Trend Overview (4H)", symbol), ("sans-serif", 30).into_font())
                .margin(20)
                .x_label_area_size(40)
                .y_label_area_size(60)
                .build_cartesian_2d(min_time..max_time, min_price..max_price)?;

            chart.configure_mesh().draw()?;

            chart.draw_series(plot_data.iter().map(|c| {
                let dt = Utc.timestamp_millis_opt(c.timestamp).unwrap();
                CandleStick::new(dt, c.open, c.high, c.low, c.close, GREEN.filled(), RED.filled(), 5)
            }))?;

            root.present()?;
        }
        Ok(filename)
    }
}
