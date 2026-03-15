import config
from data_fetcher import DataFetcher
from strategy import Strategy
from smc_strategy import SMCStrategy
import pandas as pd
import numpy as np

class Backtester:
    def __init__(self, symbol="BTC/USDT", timeframe="1h", limit=1000):
        self.fetcher = DataFetcher()
        if getattr(config, 'STRATEGY_TYPE', 'EMA') == 'SMC':
            self.strategy = SMCStrategy(risk_reward=config.RISK_REWARD_RATIO)
        else:
            self.strategy = Strategy(risk_reward=config.RISK_REWARD_RATIO)
        self.symbol = symbol
        self.timeframe = timeframe
        self.limit = limit
        self.trades = []

    def run(self):
        print(f"Fetching {self.limit} candles for {self.symbol} ({self.timeframe})...")
        df = self.fetcher.fetch_ohlcv(self.symbol, self.timeframe, self.limit)

        if df is None or df.empty:
            print("No data fetched.")
            return

        print("Applying strategy...")
        df = self.strategy.generate_signals(df)

        print("Simulating trades...")
        in_trade = False
        trade = {}

        # Calculate strategy first to debug how many signals
        signals = df[df['signal'] != 0]
        print(f"Total raw signals generated: {len(signals)}")

        # Simple backtest engine loop
        for index, row in df.iterrows():
            if in_trade:
                high = row['high']
                low = row['low']

                # Exit condition: Stop Loss Hit
                if trade['direction'] == 'LONG' and low <= trade['sl']:
                    trade['exit_price'] = trade['sl']
                    trade['exit_time'] = index
                    trade['status'] = 'LOSE'
                    trade['pnl'] = (trade['exit_price'] - trade['entry_price']) / trade['entry_price']
                    self.trades.append(trade.copy())
                    in_trade = False
                    trade = {}
                elif trade['direction'] == 'SHORT' and high >= trade['sl']:
                    trade['exit_price'] = trade['sl']
                    trade['exit_time'] = index
                    trade['status'] = 'LOSE'
                    trade['pnl'] = (trade['entry_price'] - trade['exit_price']) / trade['entry_price']
                    self.trades.append(trade.copy())
                    in_trade = False
                    trade = {}

                # Exit condition: Take Profit Hit
                elif trade['direction'] == 'LONG' and high >= trade['tp1']:
                    trade['exit_price'] = trade['tp1']
                    trade['exit_time'] = index
                    trade['status'] = 'WIN'
                    trade['pnl'] = (trade['exit_price'] - trade['entry_price']) / trade['entry_price']
                    self.trades.append(trade.copy())
                    in_trade = False
                    trade = {}
                elif trade['direction'] == 'SHORT' and low <= trade['tp1']:
                    trade['exit_price'] = trade['tp1']
                    trade['exit_time'] = index
                    trade['status'] = 'WIN'
                    trade['pnl'] = (trade['entry_price'] - trade['exit_price']) / trade['entry_price']
                    self.trades.append(trade.copy())
                    in_trade = False
                    trade = {}

            # Important: Check for entry *after* resolving exits for the same candle
            # or allow entry immediately if not in trade
            if not in_trade and row['signal'] != 0 and pd.notna(row['entry_price']) and pd.notna(row['stop_loss']):
                trade = {
                    'entry_time': index,
                    'direction': 'LONG' if row['signal'] == 1 else 'SHORT',
                    'entry_price': row['entry_price'],
                    'sl': row['stop_loss'],
                    'tp1': row['tp1'],
                    'tp2': row['tp2']
                }
                in_trade = True

        self.print_results()

    def print_results(self):
        if not self.trades:
            print("No trades executed during backtest.")
            return

        wins = [t for t in self.trades if t['status'] == 'WIN']
        losses = [t for t in self.trades if t['status'] == 'LOSE']
        total_pnl = sum(t['pnl'] for t in self.trades)

        print(f"\n--- Backtest Results ({self.symbol} {self.timeframe}) ---")
        print(f"Total Trades: {len(self.trades)}")
        print(f"Wins: {len(wins)}")
        print(f"Losses: {len(losses)}")
        print(f"Win Rate: {len(wins)/len(self.trades)*100:.2f}%")
        print(f"Total Return (Uncompounded): {total_pnl*100:.2f}%")

if __name__ == "__main__":
    bt = Backtester(limit=5000)
    bt.run()
