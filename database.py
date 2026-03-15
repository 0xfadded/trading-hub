import os
from sqlalchemy import create_engine, Column, Integer, String, Float, DateTime, Enum
from sqlalchemy.orm import declarative_base, sessionmaker
from datetime import datetime
import enum

Base = declarative_base()

class TradeStatus(enum.Enum):
    OPEN = "OPEN"
    WIN = "WIN"
    LOSE = "LOSE"

class Trade(Base):
    __tablename__ = 'trades'

    id = Column(Integer, primary_key=True)
    symbol = Column(String, nullable=False)
    timeframe = Column(String, nullable=False)
    entry_time = Column(DateTime, default=datetime.utcnow)
    exit_time = Column(DateTime, nullable=True)
    direction = Column(String, nullable=False) # 'LONG' or 'SHORT'
    entry_price = Column(Float, nullable=False)
    stop_loss = Column(Float, nullable=False)
    take_profit_1 = Column(Float, nullable=False)
    take_profit_2 = Column(Float, nullable=True)
    exit_price = Column(Float, nullable=True)
    status = Column(Enum(TradeStatus), default=TradeStatus.OPEN)
    pnl = Column(Float, nullable=True)
    tp1_hit = Column(Integer, default=0) # Boolean indicating if TP1 was hit

def get_engine(db_path='sqlite:///trading.db'):
    return create_engine(db_path)

def init_db(db_path='sqlite:///trading.db'):
    engine = get_engine(db_path)
    Base.metadata.create_all(engine)
    return sessionmaker(bind=engine)()

if __name__ == "__main__":
    print("Initializing database...")
    session = init_db('sqlite:///test_trading.db')
    print("Database initialized successfully.")
    session.close()
    if os.path.exists('test_trading.db'):
        os.remove('test_trading.db')
