import os

# Telegram Settings
TELEGRAM_BOT_TOKEN = os.environ.get("TELEGRAM_BOT_TOKEN", "YOUR_BOT_TOKEN")
TELEGRAM_CHAT_ID = os.environ.get("TELEGRAM_CHAT_ID", "YOUR_CHAT_ID")

# Binance Settings
BINANCE_API_KEY = os.environ.get("BINANCE_API_KEY", "YOUR_API_KEY")
BINANCE_API_SECRET = os.environ.get("BINANCE_API_SECRET", "YOUR_API_SECRET")

# Trading Settings
TRADING_SYMBOL = "BTC/USDT"
TIMEFRAME = "1h"
RISK_REWARD_RATIO = 2.0  # Minimum 1:2 R:R
STRATEGY_TYPE = "SMC"    # "EMA" or "SMC"

# Database Settings
DATABASE_URI = "sqlite:///trading.db"
