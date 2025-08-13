use anyhow::Result;
use futures::{Stream, StreamExt};
use tokio_stream::wrappers::IntervalStream;
use tokio::time::{self, Duration, Instant};
use crate::fixed::Fp;

#[derive(Clone, Debug)]
pub struct RawTick {
    pub symbol: String,
    pub venue: String,
    pub price: Fp,
    pub size: Fp,
    pub ts: time::OffsetDateTime,
}

#[async_trait::async_trait]
pub trait ExchangeAdapter: Send + Sync {
    async fn stream_trades(&self, _symbols: Vec<String>) -> Result<Box<dyn Stream<Item = RawTick> + Send + Unpin>>;
}

/// A stub adapter that just generates synthetic ticks. Used to keep CI green.
#[derive(Clone, Default)]
pub struct Dummy;

#[async_trait::async_trait]
impl ExchangeAdapter for Dummy {
    async fn stream_trades(&self, symbols: Vec<String>) -> Result<Box<dyn Stream<Item = RawTick> + Send + Unpin>> {
        let sym = symbols.get(0).cloned().unwrap_or_else(|| "BTC/USD".to_string());
        let start = Instant::now();
        let interval = IntervalStream::new(time::interval(Duration::from_millis(250)));
        let s = interval.enumerate().map(move |(i, _)| {
            let p = 60_000.0 + ((i as f64) % 1000.0) - 500.0;
            RawTick{
                symbol: sym.clone(),
                venue: "Dummy".to_string(),
                price: Fp::from_str(&format!("{:.2}", p)).unwrap(),
                size: Fp::from_str("0.01").unwrap(),
                ts: time::OffsetDateTime::now_utc(),
            }
        });
        Ok(Box::new(s))
    }
}
