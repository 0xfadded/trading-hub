import pandas as pd
import numpy as np

class AdvancedAnalyzer:
    def __init__(self, pivot_lookback=5, pivot_lookforward=5):
        self.lookback = pivot_lookback
        self.lookforward = pivot_lookforward

    def find_pivots(self, df):
        """Finds Pivot Highs and Pivot Lows in a DataFrame."""
        df['pivot_high'] = False
        df['pivot_low'] = False

        for i in range(self.lookback, len(df) - self.lookforward):
            is_high = True
            is_low = True
            current_high = df['high'].iloc[i]
            current_low = df['low'].iloc[i]

            # Check surrounding periods
            for j in range(1, self.lookback + 1):
                if df['high'].iloc[i - j] > current_high:
                    is_high = False
                if df['low'].iloc[i - j] < current_low:
                    is_low = False

            for j in range(1, self.lookforward + 1):
                if df['high'].iloc[i + j] > current_high:
                    is_high = False
                if df['low'].iloc[i + j] < current_low:
                    is_low = False

            if is_high:
                df.iloc[i, df.columns.get_loc('pivot_high')] = True
            if is_low:
                df.iloc[i, df.columns.get_loc('pivot_low')] = True

        return df

    def detect_elliott_wave(self, df):
        """
        Attempts a rudimentary detection of an Elliott Wave 5-wave motive pattern.
        Rules:
        Wave 2 does not retrace 100% of Wave 1.
        Wave 3 is not the shortest wave among 1, 3, 5.
        Wave 4 does not enter the price territory of Wave 1.
        """
        df = self.find_pivots(df)
        pivots = []

        # Collect recent pivots chronologically (Highs and Lows)
        for i, row in df.iterrows():
            if row['pivot_high']:
                pivots.append({'type': 'high', 'val': row['high'], 'time': i})
            elif row['pivot_low']:
                pivots.append({'type': 'low', 'val': row['low'], 'time': i})

        if len(pivots) < 6:
            return "Insufficient pivots for Elliott Wave analysis."

        # Analyze the last 6 pivots (Points 0 to 5)
        recent = pivots[-6:]

        # Check for Bullish Motive Wave
        # Needs sequence: Low(0) -> High(1) -> Low(2) -> High(3) -> Low(4) -> High(5)
        if (recent[0]['type'] == 'low' and recent[1]['type'] == 'high' and
            recent[2]['type'] == 'low' and recent[3]['type'] == 'high' and
            recent[4]['type'] == 'low' and recent[5]['type'] == 'high'):

            p0, p1, p2, p3, p4, p5 = [p['val'] for p in recent]

            w1 = p1 - p0
            w2 = p1 - p2
            w3 = p3 - p2
            w4 = p3 - p4
            w5 = p5 - p4

            # Rule 1: W2 doesn't retrace > 100% of W1 (p2 > p0)
            rule1 = p2 > p0
            # Rule 2: W3 is not shortest (w3 > w1 or w3 > w5)
            rule2 = w3 > w1 or w3 > w5
            # Rule 3: W4 doesn't enter W1 territory (p4 > p1)
            rule3 = p4 > p1

            if rule1 and rule2 and rule3:
                return "Bullish 5-Wave Motive Detected"

        # Check for Bearish Motive Wave
        # Needs sequence: High(0) -> Low(1) -> High(2) -> Low(3) -> High(4) -> Low(5)
        elif (recent[0]['type'] == 'high' and recent[1]['type'] == 'low' and
              recent[2]['type'] == 'high' and recent[3]['type'] == 'low' and
              recent[4]['type'] == 'high' and recent[5]['type'] == 'low'):

            p0, p1, p2, p3, p4, p5 = [p['val'] for p in recent]

            w1 = p0 - p1
            w2 = p2 - p1
            w3 = p2 - p3
            w4 = p4 - p3
            w5 = p4 - p5

            rule1 = p2 < p0
            rule2 = w3 > w1 or w3 > w5
            rule3 = p4 < p1

            if rule1 and rule2 and rule3:
                return "Bearish 5-Wave Motive Detected"

        return "No clear Elliott Wave pattern."

    def detect_wyckoff(self, df):
        """
        Attempts a basic detection of Wyckoff Accumulation/Distribution
        by looking for prolonged sideways movement (ranging) followed by a spring/upthrust.
        """
        # Look at the last 100 periods
        if len(df) < 100:
             return "Insufficient data for Wyckoff."

        recent_df = df.tail(100)

        # Calculate range
        highest_high = recent_df['high'].max()
        lowest_low = recent_df['low'].min()
        price_range = highest_high - lowest_low

        # Calculate standard deviation of close to determine if it's "ranging"
        std_dev = recent_df['close'].std()
        mean_price = recent_df['close'].mean()

        # If std dev is low relative to the price, it might be ranging
        is_ranging = (std_dev / mean_price) < 0.05  # Arbitrary threshold (5%)

        if is_ranging:
            # Check last 10 candles for a spring (dip below lowest_low then recover)
            very_recent = recent_df.tail(10)
            if very_recent['low'].min() <= lowest_low and very_recent.iloc[-1]['close'] > lowest_low + (price_range * 0.1):
                return "Potential Wyckoff Accumulation (Spring detected)"

            # Check last 10 candles for an upthrust (spike above highest_high then drop)
            if very_recent['high'].max() >= highest_high and very_recent.iloc[-1]['close'] < highest_high - (price_range * 0.1):
                return "Potential Wyckoff Distribution (Upthrust detected)"

            return "Potential Wyckoff Phase (Sideways/Building Cause)"

        return "No clear Wyckoff phase (Trending market)"

if __name__ == "__main__":
    analyzer = AdvancedAnalyzer()
    # Simple syntax/logic check using dummy data
    dates = pd.date_range('2023-01-01', periods=200, freq='h')
    df = pd.DataFrame({'high': np.random.rand(200)*10+100, 'low': np.random.rand(200)*10+90, 'close': np.random.rand(200)*10+95}, index=dates)
    print("Elliott Wave:", analyzer.detect_elliott_wave(df))
    print("Wyckoff:", analyzer.detect_wyckoff(df))
