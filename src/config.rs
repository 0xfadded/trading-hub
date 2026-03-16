use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub telegram_bot_token: String,
    pub telegram_chat_id: String,
    pub binance_base_url: String,
    pub trading_symbol: String,
    pub timeframe: String,
    pub risk_reward_ratio: f64,
    pub strategy_type: String, // "EMA" or "SMC"
    pub database_path: String,
    pub mock_mode: bool,
}

impl Config {
    pub fn new() -> Self {
        dotenv::dotenv().ok(); // Load .env file if exists

        let bot_token = env::var("TELEGRAM_BOT_TOKEN").unwrap_or_else(|_| "YOUR_BOT_TOKEN".to_string());
        let chat_id = env::var("TELEGRAM_CHAT_ID").unwrap_or_else(|_| "YOUR_CHAT_ID".to_string());

        let mock_mode = bot_token == "YOUR_BOT_TOKEN" || chat_id == "YOUR_CHAT_ID";

        Config {
            telegram_bot_token: bot_token,
            telegram_chat_id: chat_id,
            binance_base_url: env::var("BINANCE_BASE_URL").unwrap_or_else(|_| "https://api.binance.us".to_string()),
            trading_symbol: env::var("TRADING_SYMBOL").unwrap_or_else(|_| "BTCUSDT".to_string()),
            timeframe: env::var("TIMEFRAME").unwrap_or_else(|_| "1h".to_string()),
            risk_reward_ratio: env::var("RISK_REWARD_RATIO").unwrap_or_else(|_| "2.0".to_string()).parse().unwrap_or(2.0),
            strategy_type: env::var("STRATEGY_TYPE").unwrap_or_else(|_| "SMC".to_string()),
            database_path: env::var("DATABASE_PATH").unwrap_or_else(|_| "trading.db".to_string()),
            mock_mode,
        }
    }
}
