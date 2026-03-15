import config
from data_fetcher import DataFetcher
from strategy import Strategy
from visualizer import Visualizer
from notifier import Notifier
from advanced_analysis import AdvancedAnalyzer
import time

class TrendAnalyzer:
    def __init__(self, fetcher=None, notifier=None, visualizer=None):
        self.fetcher = fetcher or DataFetcher()
        self.notifier = notifier or Notifier()
        self.visualizer = visualizer or Visualizer()
        self.strategy = Strategy()  # Use strategy to calculate EMAs
        self.advanced_analyzer = AdvancedAnalyzer()
        self.symbol = config.TRADING_SYMBOL
        self.timeframes = ['1h', '4h', '1d', '1w']

    def analyze(self):
        """Fetches data across multiple timeframes and determines the overall trend."""
        print(f"Running Trend Analysis for {self.symbol}...")

        analysis = {}
        df_dict = {}

        for tf in self.timeframes:
            df = self.fetcher.fetch_ohlcv(self.symbol, tf, limit=100)
            if df is not None and not df.empty:
                # Apply strategy to calculate EMAs on this timeframe
                df = self.strategy.generate_signals(df)
                df_dict[tf] = df

                # Determine trend based on last close vs EMAs
                last_row = df.iloc[-1]
                close = last_row['close']
                ema_short = last_row['ema_short']
                ema_long = last_row['ema_long']

                if close > ema_short and ema_short > ema_long:
                    trend = "Strong Bullish 🟢"
                elif close > ema_long:
                    trend = "Bullish ↗️"
                elif close < ema_short and ema_short < ema_long:
                    trend = "Strong Bearish 🔴"
                elif close < ema_long:
                    trend = "Bearish ↘️"
                else:
                    trend = "Neutral ↔️"

                wyckoff = self.advanced_analyzer.detect_wyckoff(df)
                elliott = self.advanced_analyzer.detect_elliott_wave(df)

                analysis[tf] = {
                    'trend': trend,
                    'close': close,
                    'ema_short': ema_short,
                    'ema_long': ema_long,
                    'wyckoff': wyckoff,
                    'elliott': elliott
                }

            # Rate limiting pause
            time.sleep(1)

        # Build notification text
        message = f"📊 *Trend Analysis for {self.symbol}*\n\n"
        for tf in self.timeframes:
            if tf in analysis:
                data = analysis[tf]
                message += f"*{tf.upper()}*: {data['trend']}\n"
                message += f"  Close: {data['close']:.2f} | EMA9: {data['ema_short']:.2f} | EMA21: {data['ema_long']:.2f}\n"
                message += f"  Wyckoff: {data['wyckoff']}\n"
                message += f"  Elliott: {data['elliott']}\n\n"

        # Generate combined/representative chart
        chart_path = None
        if df_dict:
            try:
                # To make Visualizer happy, it needs an output_dir and to run properly.
                # Generate an image using the first available timeframe or a hardcoded one
                chart_path = self.visualizer.generate_trend_chart(df_dict)
            except Exception as e:
                print(f"Error generating trend chart: {e}")

        # Send notifications
        self.notifier.send_message(message)
        if chart_path:
            self.notifier.send_image(chart_path, caption=f"Overall Trend Overview for {self.symbol}")

if __name__ == "__main__":
    analyzer = TrendAnalyzer()
    analyzer.analyze()
