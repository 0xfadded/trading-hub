import mplfinance as mpf
import pandas as pd
import os

class Visualizer:
    def __init__(self, output_dir='charts'):
        self.output_dir = output_dir
        if not os.path.exists(output_dir):
            os.makedirs(output_dir)

    def generate_trade_chart(self, df, trade_info, filename='trade_setup.png'):
        """
        Generates a candlestick chart with Entry, SL, and TP lines
        `df`: OHLCV DataFrame
        `trade_info`: Dictionary with 'entry', 'sl', 'tp1', 'tp2', 'direction'
        """
        if df.empty:
            return None

        filepath = os.path.join(self.output_dir, filename)

        # Prepare horizontal lines
        hline_kwargs = dict(linestyle='--', linewidths=1.5)

        # Determine colors based on direction
        is_long = trade_info.get('direction', 'LONG') == 'LONG'
        entry_color = 'blue'
        sl_color = 'red'
        tp_color = 'green'

        hline_prices = [trade_info['entry'], trade_info['sl'], trade_info['tp1']]
        hline_colors = [entry_color, sl_color, tp_color]

        if 'tp2' in trade_info and trade_info['tp2'] and not pd.isna(trade_info['tp2']):
             hline_prices.append(trade_info['tp2'])
             hline_colors.append('darkgreen')

        hlines = dict(hlines=hline_prices, colors=hline_colors, **hline_kwargs)

        # Add EMAs if they exist in df
        addplot = []
        if 'ema_short' in df.columns and 'ema_long' in df.columns:
            addplot.append(mpf.make_addplot(df['ema_short'], color='orange', width=1.0))
            addplot.append(mpf.make_addplot(df['ema_long'], color='purple', width=1.0))

        title = f"{trade_info.get('symbol', 'Symbol')} - {trade_info.get('timeframe', 'TF')} ({trade_info.get('direction', 'DIR')})"

        # Ensure we only plot the last N bars for clarity
        plot_df = df.tail(100)

        # Trim addplot to match length of plot_df
        ap_trimmed = [mpf.make_addplot(plot_df['ema_short'], color='orange', width=1.0),
                      mpf.make_addplot(plot_df['ema_long'], color='purple', width=1.0)] if addplot else []

        mpf.plot(
            plot_df,
            type='candle',
            style='charles',
            title=title,
            hlines=hlines,
            addplot=ap_trimmed,
            volume=False,
            savefig=filepath,
            figratio=(16,9)
        )

        return filepath

    def generate_trend_chart(self, df_dict, filename='trend_analysis.png'):
        """
        Generates a multi-timeframe trend visualization
        df_dict: Dictionary mapping timeframe strings (e.g., '1h', '4h', '1d', '1w') to DataFrames
        """
        filepath = os.path.join(self.output_dir, filename)

        # mpf doesn't easily support subplots with different timeframes out of the box for completely separate data
        # To keep it simple, we'll plot the highest timeframe in focus or a combined text image,
        # but let's just plot the 4H chart with EMAs as the representative trend chart,
        # and we can send textual analysis for the rest via the bot.

        # Pick the most representative timeframe (e.g., '4h')
        tf_to_plot = '4h' if '4h' in df_dict else list(df_dict.keys())[0]
        df = df_dict[tf_to_plot].tail(100)

        addplot = []
        if 'ema_short' in df.columns and 'ema_long' in df.columns:
            addplot.append(mpf.make_addplot(df['ema_short'], color='orange', width=1.0))
            addplot.append(mpf.make_addplot(df['ema_long'], color='purple', width=1.0))

        mpf.plot(
            df,
            type='candle',
            style='yahoo',
            title=f"Trend Overview ({tf_to_plot})",
            addplot=addplot,
            volume=False,
            savefig=filepath,
            figratio=(16,9)
        )

        return filepath
