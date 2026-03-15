import time
import schedule
import config
from data_fetcher import DataFetcher
from strategy import Strategy
from smc_strategy import SMCStrategy
from visualizer import Visualizer
from notifier import Notifier
from trend_analyzer import TrendAnalyzer
from database import init_db, Trade, TradeStatus

class TradingBot:
    def __init__(self):
        self.fetcher = DataFetcher()

        if getattr(config, 'STRATEGY_TYPE', 'EMA') == 'SMC':
            self.strategy = SMCStrategy(risk_reward=config.RISK_REWARD_RATIO)
        else:
            self.strategy = Strategy(risk_reward=config.RISK_REWARD_RATIO)

        self.visualizer = Visualizer()
        self.notifier = Notifier()
        self.db_session = init_db()
        self.symbol = config.TRADING_SYMBOL
        self.timeframe = config.TIMEFRAME
        self.last_signal_time = None

    def check_signals(self):
        print(f"Checking for new signals on {self.symbol} ({self.timeframe})...")
        df = self.fetcher.fetch_ohlcv(self.symbol, self.timeframe, limit=100)

        if df is None or df.empty:
            return

        df = self.strategy.generate_signals(df)

        # Check the latest completed candle or current candle
        last_row = df.iloc[-1]

        if last_row['signal'] != 0 and last_row.name != self.last_signal_time:
            self.last_signal_time = last_row.name
            direction = 'LONG' if last_row['signal'] == 1 else 'SHORT'

            trade_info = {
                'symbol': self.symbol,
                'timeframe': self.timeframe,
                'direction': direction,
                'entry': last_row['entry_price'],
                'sl': last_row['stop_loss'],
                'tp1': last_row['tp1'],
                'tp2': last_row['tp2']
            }

            # Save to database
            new_trade = Trade(
                symbol=self.symbol,
                timeframe=self.timeframe,
                direction=direction,
                entry_price=trade_info['entry'],
                stop_loss=trade_info['sl'],
                take_profit_1=trade_info['tp1'],
                take_profit_2=trade_info['tp2'],
                status=TradeStatus.OPEN,
                tp1_hit=0
            )
            self.db_session.add(new_trade)
            self.db_session.commit()

            # Generate Chart
            chart_path = self.visualizer.generate_trade_chart(df, trade_info)

            # Notify Telegram
            msg = f"🚨 *NEW SIGNAL* 🚨\n\n" \
                  f"Symbol: {self.symbol}\n" \
                  f"Direction: {direction}\n" \
                  f"Entry: {trade_info['entry']:.2f}\n" \
                  f"Stop Loss: {trade_info['sl']:.2f}\n" \
                  f"Take Profit 1: {trade_info['tp1']:.2f}\n" \
                  f"Take Profit 2: {trade_info['tp2']:.2f}\n" \
                  f"Risk:Reward: 1:{config.RISK_REWARD_RATIO}\n"

            self.notifier.send_message(msg)
            if chart_path:
                self.notifier.send_image(chart_path, caption=f"{direction} setup on {self.symbol}")

    def update_open_trades(self):
        """Check open trades to see if they hit SL or TP"""
        open_trades = self.db_session.query(Trade).filter(Trade.status == TradeStatus.OPEN).all()
        if not open_trades:
            return

        current_price = self.fetcher.fetch_current_price(self.symbol)
        if not current_price:
            return

        for trade in open_trades:
            close_trade = False
            status = None
            exit_price = None

            if trade.direction == 'LONG':
                # Check Stop Loss
                if current_price <= trade.stop_loss:
                    close_trade, status, exit_price = True, TradeStatus.LOSE, trade.stop_loss
                # Check TP2
                elif trade.take_profit_2 and current_price >= trade.take_profit_2:
                    close_trade, status, exit_price = True, TradeStatus.WIN, trade.take_profit_2
                # Check TP1
                elif not trade.tp1_hit and current_price >= trade.take_profit_1:
                    trade.tp1_hit = 1
                    # Move SL to Entry to secure risk free trade after TP1
                    trade.stop_loss = trade.entry_price
                    self.db_session.commit()
                    msg = f"🟢 *PARTIAL TAKE PROFIT 1 HIT* 🟢\n\n" \
                          f"Symbol: {trade.symbol}\n" \
                          f"Direction: {trade.direction}\n" \
                          f"Price: {current_price:.2f}\n" \
                          f"Action: Locked in partial profits. Moved SL to Entry ({trade.entry_price:.2f})."
                    self.notifier.send_message(msg)

            elif trade.direction == 'SHORT':
                # Check Stop Loss
                if current_price >= trade.stop_loss:
                    close_trade, status, exit_price = True, TradeStatus.LOSE, trade.stop_loss
                # Check TP2
                elif trade.take_profit_2 and current_price <= trade.take_profit_2:
                    close_trade, status, exit_price = True, TradeStatus.WIN, trade.take_profit_2
                # Check TP1
                elif not trade.tp1_hit and current_price <= trade.take_profit_1:
                    trade.tp1_hit = 1
                    # Move SL to Entry
                    trade.stop_loss = trade.entry_price
                    self.db_session.commit()
                    msg = f"🟢 *PARTIAL TAKE PROFIT 1 HIT* 🟢\n\n" \
                          f"Symbol: {trade.symbol}\n" \
                          f"Direction: {trade.direction}\n" \
                          f"Price: {current_price:.2f}\n" \
                          f"Action: Locked in partial profits. Moved SL to Entry ({trade.entry_price:.2f})."
                    self.notifier.send_message(msg)

            if close_trade:
                import datetime
                trade.status = status
                trade.exit_price = exit_price
                trade.exit_time = datetime.datetime.utcnow()

                # Calculate PNL based on average exit if TP1 was hit, otherwise full exit
                # Assuming 50% closed at TP1, 50% at final exit (either TP2 or Break Even at SL)
                if trade.tp1_hit:
                    avg_exit_price = (trade.take_profit_1 + exit_price) / 2
                else:
                    avg_exit_price = exit_price

                if trade.direction == 'LONG':
                    trade.pnl = (avg_exit_price - trade.entry_price) / trade.entry_price
                else:
                    trade.pnl = (trade.entry_price - avg_exit_price) / trade.entry_price

                self.db_session.commit()

                # Notify
                emoji = "✅" if status == TradeStatus.WIN else "❌"
                if trade.tp1_hit and status == TradeStatus.LOSE:
                    emoji = "➖" # Break even
                    status_str = "CLOSED (BREAK EVEN AFTER TP1)"
                else:
                    status_str = status.name

                msg = f"{emoji} *TRADE CLOSED* {emoji}\n\n" \
                      f"Symbol: {trade.symbol}\n" \
                      f"Direction: {trade.direction}\n" \
                      f"Status: {status_str}\n" \
                      f"Final Exit: {exit_price:.2f}\n" \
                      f"Total PNL: {trade.pnl*100:.2f}%\n"
                self.notifier.send_message(msg)

def run_bot(test_mode=False):
    print("Starting Trading Bot...")
    bot = TradingBot()
    analyzer = TrendAnalyzer(bot.fetcher, bot.notifier, bot.visualizer)

    # Schedule trend analysis at exact UTC 4H candle close times
    # Binance 4H candles close at 00:00, 04:00, 08:00, 12:00, 16:00, 20:00 UTC
    # Using schedule module to run at these specific times in UTC
    # Since schedule module uses local time, we configure it carefully or just run a loop check
    schedule.every().day.at("00:00", "UTC").do(analyzer.analyze)
    schedule.every().day.at("04:00", "UTC").do(analyzer.analyze)
    schedule.every().day.at("08:00", "UTC").do(analyzer.analyze)
    schedule.every().day.at("12:00", "UTC").do(analyzer.analyze)
    schedule.every().day.at("16:00", "UTC").do(analyzer.analyze)
    schedule.every().day.at("20:00", "UTC").do(analyzer.analyze)

    # Initial run for tests
    analyzer.analyze()
    bot.check_signals()
    bot.update_open_trades()

    if test_mode:
        print("Test mode completed. Exiting.")
        return

    print("Entering live loop...")
    while True:
        try:
            schedule.run_pending()
            # In a real scenario, you'd check signals every few minutes depending on timeframe
            # Here we check every 5 minutes
            bot.check_signals()
            bot.update_open_trades()
            time.sleep(300)
        except Exception as e:
            print(f"Error in main loop: {e}")
            time.sleep(60)

if __name__ == "__main__":
    import sys
    test_mode = '--test' in sys.argv
    run_bot(test_mode=test_mode)
