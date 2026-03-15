import pandas as pd
import numpy as np

class Strategy:
    def __init__(self, short_ema_period=9, long_ema_period=21, atr_period=14, risk_reward=2.0):
        self.short_ema_period = short_ema_period
        self.long_ema_period = long_ema_period
        self.atr_period = atr_period
        self.risk_reward = risk_reward

    def generate_signals(self, df):
        """
        Calculates EMA crossover strategy and determines entry, SL, TP levels
        Returns a dataframe with signals
        """
        # Calculate EMAs
        df['ema_short'] = df['close'].ewm(span=self.short_ema_period, adjust=False).mean()
        df['ema_long'] = df['close'].ewm(span=self.long_ema_period, adjust=False).mean()

        # Calculate ATR for dynamic stop loss
        high_low = df['high'] - df['low']
        high_close = np.abs(df['high'] - df['close'].shift())
        low_close = np.abs(df['low'] - df['close'].shift())
        ranges = pd.concat([high_low, high_close, low_close], axis=1)
        true_range = np.max(ranges, axis=1)
        df['atr'] = true_range.rolling(self.atr_period).mean()

        # Initialize signal columns
        df['signal'] = 0  # 1 for Buy, -1 for Sell
        df['entry_price'] = np.nan
        df['stop_loss'] = np.nan
        df['tp1'] = np.nan
        df['tp2'] = np.nan

        # Generate signals (Crossover)
        # 1. Short EMA crosses above Long EMA -> Buy
        # 2. Short EMA crosses below Long EMA -> Sell
        buy_signal = (df['ema_short'] > df['ema_long']) & (df['ema_short'].shift(1) <= df['ema_long'].shift(1))
        sell_signal = (df['ema_short'] < df['ema_long']) & (df['ema_short'].shift(1) >= df['ema_long'].shift(1))

        # We set signals using boolean indexing
        df.loc[buy_signal, 'signal'] = 1
        df.loc[sell_signal, 'signal'] = -1

        # Calculate trade parameters
        for index in df[df['signal'] != 0].index:
            signal_type = df.loc[index, 'signal']
            entry = df.loc[index, 'close']
            atr = df.loc[index, 'atr']

            # Prevent NaN ATR from crashing
            if pd.isna(atr):
                continue

            df.loc[index, 'entry_price'] = entry

            if signal_type == 1: # Long
                sl = entry - (atr * 1.5)  # SL is 1.5 ATR below entry
                risk = entry - sl
                tp1 = entry + (risk * self.risk_reward)
                tp2 = entry + (risk * (self.risk_reward * 1.5)) # Optional TP2 for optimization
            elif signal_type == -1: # Short
                sl = entry + (atr * 1.5)  # SL is 1.5 ATR above entry
                risk = sl - entry
                tp1 = entry - (risk * self.risk_reward)
                tp2 = entry - (risk * (self.risk_reward * 1.5))

            df.loc[index, 'stop_loss'] = sl
            df.loc[index, 'tp1'] = tp1
            df.loc[index, 'tp2'] = tp2

        return df
