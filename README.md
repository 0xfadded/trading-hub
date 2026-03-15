# Crypto Trading Bot & Analytics

A comprehensive Python-based trading bot that fetches data from Binance, applies a customizable trading strategy (EMA Crossover by default), performs backtesting, visualizes setups, and sends notifications (including charts and trend analysis) to a Telegram channel. Trade outcomes are stored in a local SQLite database for analytics.

## Features

- **Binance Integration**: Fetches real-time and historical OHLCV data using `ccxt`.
- **Trading Strategy**: Built-in EMA Crossover strategy ensuring at least a 1:2 Risk:Reward ratio using ATR for dynamic Stop Loss calculations.
- **Visualizations**: Generates candlestick charts marking Entry, Stop Loss, and Take Profit levels using `mplfinance`.
- **Telegram Notifications**: Notifies a specified Telegram channel/chat when:
  - A new trade signal is generated (includes setup chart).
  - An open trade hits Stop Loss or Take Profit.
  - Multi-timeframe trend analysis completes (runs every 4 hours).
- **Backtesting Engine**: Simulate the strategy on historical data to evaluate Win Rate and Total Return.
- **Analytics Database**: Stores trade history (Entry, Exit, SL, TP, PNL, Win/Lose status) locally in SQLite.

## Installation

1. Clone this repository.
2. Install the required dependencies:
   ```bash
   pip install -r requirements.txt
   ```

## Configuration

Edit `config.py` to set up your environment or set them as environment variables:

- `TELEGRAM_BOT_TOKEN`: Your Telegram Bot API token.
- `TELEGRAM_CHAT_ID`: The Chat ID where notifications should be sent.
- `TRADING_SYMBOL`: Default is `BTC/USDT`.
- `TIMEFRAME`: Default is `1h`.

If tokens are not provided, the bot runs in a mock mode, printing messages to the console instead of sending them to Telegram.

## Usage

### 1. Initialize Database
Run the database script once to create `trading.db`:
```bash
python database.py
```

### 2. Backtesting
Test the strategy against historical data to see how it performs:
```bash
python backtest.py
```

### 3. Start Live Bot
To run the live bot, which checks for signals, updates open trades, and schedules trend analysis:
```bash
python main.py
```

To run a quick test mode to ensure all components run without errors:
```bash
python main.py --test
```

## Strategy Customization
You can replace or modify the trading strategy in `strategy.py`. Ensure the `generate_signals` method returns a DataFrame with `signal` (1 for Buy, -1 for Sell), `entry_price`, `stop_loss`, `tp1`, and `tp2` columns to remain compatible with the visualizer and main bot.
