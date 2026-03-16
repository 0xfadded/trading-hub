use reqwest::Client;
use serde_json::Value;
use std::error::Error;
use crate::models::Candle;

pub struct BinanceClient {
    client: Client,
    base_url: String,
}

impl BinanceClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.to_string(),
        }
    }

    pub async fn fetch_ohlcv(&self, symbol: &str, timeframe: &str, limit: u32) -> Result<Vec<Candle>, Box<dyn Error + Send + Sync>> {
        let url = format!("{}/api/v3/klines?symbol={}&interval={}&limit={}", self.base_url, symbol, timeframe, limit);
        let resp = self.client.get(&url).send().await?.json::<Vec<Vec<Value>>>().await?;

        let mut candles = Vec::new();
        for kline in resp {
            if kline.len() >= 6 {
                let timestamp = kline[0].as_i64().unwrap_or(0);
                let open: f64 = kline[1].as_str().unwrap_or("0").parse().unwrap_or(0.0);
                let high: f64 = kline[2].as_str().unwrap_or("0").parse().unwrap_or(0.0);
                let low: f64 = kline[3].as_str().unwrap_or("0").parse().unwrap_or(0.0);
                let close: f64 = kline[4].as_str().unwrap_or("0").parse().unwrap_or(0.0);
                let volume: f64 = kline[5].as_str().unwrap_or("0").parse().unwrap_or(0.0);

                candles.push(Candle {
                    timestamp,
                    open,
                    high,
                    low,
                    close,
                    volume,
                });
            }
        }
        Ok(candles)
    }

    pub async fn fetch_current_price(&self, symbol: &str) -> Result<f64, Box<dyn Error + Send + Sync>> {
        let url = format!("{}/api/v3/ticker/price?symbol={}", self.base_url, symbol);
        let resp: Value = self.client.get(&url).send().await?.json().await?;

        let price_str = resp.get("price").and_then(|v| v.as_str()).unwrap_or("0");
        Ok(price_str.parse::<f64>().unwrap_or(0.0))
    }
}

pub struct TelegramClient {
    client: Client,
    bot_token: String,
    chat_id: String,
    mock_mode: bool,
}

impl TelegramClient {
    pub fn new(bot_token: &str, chat_id: &str, mock_mode: bool) -> Self {
        Self {
            client: Client::new(),
            bot_token: bot_token.to_string(),
            chat_id: chat_id.to_string(),
            mock_mode,
        }
    }

    pub async fn send_message(&self, text: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        if self.mock_mode {
            println!("[Telegram MOCK] Message:\n{}", text);
            return Ok(());
        }

        let url = format!("https://api.telegram.org/bot{}/sendMessage", self.bot_token);
        let params = [
            ("chat_id", self.chat_id.as_str()),
            ("text", text),
            ("parse_mode", "Markdown"),
        ];

        self.client.post(&url).form(&params).send().await?;
        Ok(())
    }

    pub async fn send_image(&self, image_path: &str, caption: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        if self.mock_mode {
            println!("[Telegram MOCK] Image: {} with caption: {}", image_path, caption);
            return Ok(());
        }

        let url = format!("https://api.telegram.org/bot{}/sendPhoto", self.bot_token);

        // Read file bytes
        let file_bytes = std::fs::read(image_path)?;
        let part = reqwest::multipart::Part::bytes(file_bytes)
            .file_name(image_path.to_string());

        let form = reqwest::multipart::Form::new()
            .text("chat_id", self.chat_id.clone())
            .text("caption", caption.to_string())
            .text("parse_mode", "Markdown".to_string())
            .part("photo", part);

        self.client.post(&url).multipart(form).send().await?;
        Ok(())
    }
}
