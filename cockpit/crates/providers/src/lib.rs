use beancan_core::MarketEvent;
use tokio::sync::broadcast;

pub type EventTx = broadcast::Sender<MarketEvent>;
pub type EventRx = broadcast::Receiver<MarketEvent>;

pub trait MarketDataProvider: Send + Sync {
    fn subscribe_quotes(&self, _symbols: Vec<String>) -> anyhow::Result<()>;
    fn subscribe_candles_1m(&self, _symbols: Vec<String>) -> anyhow::Result<()>;
    fn events(&self) -> EventRx;
}

pub struct NullProvider {
    tx: EventTx,
}

impl NullProvider {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(1024);
        Self { tx }
    }
}

impl MarketDataProvider for NullProvider {
    fn subscribe_quotes(&self, _symbols: Vec<String>) -> anyhow::Result<()> {
        Ok(())
    }

    fn subscribe_candles_1m(&self, _symbols: Vec<String>) -> anyhow::Result<()> {
        Ok(())
    }

    fn events(&self) -> EventRx {
        self.tx.subscribe()
    }
}
