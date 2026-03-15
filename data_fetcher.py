import ccxt
import pandas as pd
import time
from datetime import datetime

class DataFetcher:
    def __init__(self):
        # Use Binance US or a different exchange/API endpoint if Binance global is restricted
        # However, we can bypass this by not fetching exchange info on load
        # Or using a different base url if needed, but let's try just catching and maybe using binanceus for testing
        self.exchange = ccxt.binanceus({
            'enableRateLimit': True,
        })

    def fetch_ohlcv(self, symbol, timeframe, limit=500):
        """Fetch historical OHLCV data from Binance"""
        try:
            bars = self.exchange.fetch_ohlcv(symbol, timeframe, limit=limit)
            df = pd.DataFrame(bars, columns=['timestamp', 'open', 'high', 'low', 'close', 'volume'])
            df['timestamp'] = pd.to_datetime(df['timestamp'], unit='ms')
            df.set_index('timestamp', inplace=True)
            return df
        except Exception as e:
            print(f"Error fetching data: {e}")
            return None

    def fetch_current_price(self, symbol):
        """Fetch real-time price"""
        try:
            ticker = self.exchange.fetch_ticker(symbol)
            return ticker['last']
        except Exception as e:
            print(f"Error fetching price: {e}")
            return None

if __name__ == "__main__":
    fetcher = DataFetcher()
    print("Testing OHLCV fetch for BTC/USDT (1h):")
    df = fetcher.fetch_ohlcv("BTC/USDT", "1h", limit=5)
    print(df)
    print("\nTesting Current Price fetch for BTC/USDT:")
    price = fetcher.fetch_current_price("BTC/USDT")
    print(f"Current Price: {price}")
