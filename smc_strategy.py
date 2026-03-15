import pandas as pd
import numpy as np

class SMCStrategy:
    def __init__(self, risk_reward=2.0, lookback=20):
        self.risk_reward = risk_reward
        self.lookback = lookback

    def generate_signals(self, df):
        """
        Calculates Smart Money Concepts (FVG, OB)
        Generates trade setups with minimum 1:2 R:R.
        """
        # Ensure 'signal', 'entry_price', 'stop_loss', 'tp1', 'tp2' columns exist
        df['signal'] = 0
        df['entry_price'] = np.nan
        df['stop_loss'] = np.nan
        df['tp1'] = np.nan
        df['tp2'] = np.nan

        # Calculate ATR for dynamic TP extensions if needed (using 14 period)
        high_low = df['high'] - df['low']
        high_close = np.abs(df['high'] - df['close'].shift())
        low_close = np.abs(df['low'] - df['close'].shift())
        ranges = pd.concat([high_low, high_close, low_close], axis=1)
        true_range = np.max(ranges, axis=1)
        df['atr'] = true_range.rolling(14).mean()

        # Simple Fair Value Gap (FVG) Detection
        # Bullish FVG: Low of candle 3 is higher than High of candle 1
        df['fvg_bullish'] = (df['low'] > df['high'].shift(2)) & (df['close'] > df['open'])
        # Bearish FVG: High of candle 3 is lower than Low of candle 1
        df['fvg_bearish'] = (df['high'] < df['low'].shift(2)) & (df['close'] < df['open'])

        # Basic Order Block (OB) Detection
        # Bullish OB: Last down candle before an impulsive up move (marked by FVG)
        df['ob_bullish'] = False
        df['ob_bearish'] = False

        # Find recent lows/highs for Break of Structure (BOS)
        df['rolling_max'] = df['high'].rolling(self.lookback).max()
        df['rolling_min'] = df['low'].rolling(self.lookback).min()

        for i in range(2, len(df)):
            # Check for Bullish setup
            if df['fvg_bullish'].iloc[i]:
                # Look back 1 candle for the Order Block (the last down candle)
                if df['close'].iloc[i-1] < df['open'].iloc[i-1]:
                    # Bullish Order Block found
                    ob_high = df['high'].iloc[i-1]
                    ob_low = df['low'].iloc[i-1]

                    # Entry on retest of OB
                    entry = ob_high
                    sl = ob_low - (df['atr'].iloc[i] * 0.5) # Buffer below OB low

                    risk = entry - sl

                    # Ensure minimum 1:2 R:R
                    if risk > 0:
                        tp1 = entry + (risk * self.risk_reward)
                        tp2 = entry + (risk * (self.risk_reward * 1.5))

                        df.loc[df.index[i], 'signal'] = 1
                        df.loc[df.index[i], 'entry_price'] = entry
                        df.loc[df.index[i], 'stop_loss'] = sl
                        df.loc[df.index[i], 'tp1'] = tp1
                        df.loc[df.index[i], 'tp2'] = tp2

            # Check for Bearish setup
            elif df['fvg_bearish'].iloc[i]:
                # Look back 1 candle for the Order Block (the last up candle)
                if df['close'].iloc[i-1] > df['open'].iloc[i-1]:
                    # Bearish Order Block found
                    ob_high = df['high'].iloc[i-1]
                    ob_low = df['low'].iloc[i-1]

                    # Entry on retest of OB low
                    entry = ob_low
                    sl = ob_high + (df['atr'].iloc[i] * 0.5) # Buffer above OB high

                    risk = sl - entry

                    # Ensure minimum 1:2 R:R
                    if risk > 0:
                        tp1 = entry - (risk * self.risk_reward)
                        tp2 = entry - (risk * (self.risk_reward * 1.5))

                        df.loc[df.index[i], 'signal'] = -1
                        df.loc[df.index[i], 'entry_price'] = entry
                        df.loc[df.index[i], 'stop_loss'] = sl
                        df.loc[df.index[i], 'tp1'] = tp1
                        df.loc[df.index[i], 'tp2'] = tp2

        # To keep charts working, let's inject dummy EMAs so visualizer doesn't crash
        # if it expects them, or just use close prices
        df['ema_short'] = df['close'].ewm(span=9, adjust=False).mean()
        df['ema_long'] = df['close'].ewm(span=21, adjust=False).mean()

        return df

if __name__ == "__main__":
    strategy = SMCStrategy()
    dates = pd.date_range('2023-01-01', periods=100, freq='h')
    df = pd.DataFrame({
        'open': np.random.rand(100) * 1000 + 40000,
        'high': np.random.rand(100) * 1000 + 40500,
        'low': np.random.rand(100) * 1000 + 39500,
        'close': np.random.rand(100) * 1000 + 40000,
    }, index=dates)
    df = strategy.generate_signals(df)
    signals = df[df['signal'] != 0]
    print(f"SMC Signals generated: {len(signals)}")
