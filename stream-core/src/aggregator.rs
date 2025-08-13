use std::collections::VecDeque;
use std::collections::HashMap;
use crate::fixed::Fp;
use crate::adapter::RawTick;
use proto::pb;

#[derive(Clone, Copy, Debug)]
pub struct Tf {
    pub label: &'static str,
    pub window: usize, // how many ticks to keep
}

pub const TIMEFRAMES: &[Tf] = &[
    Tf{ label: "1s", window: 20 },
    Tf{ label: "5s", window: 100 },
    Tf{ label: "30s", window: 600 },
];

#[derive(Default)]
pub struct Aggregator {
    // symbol -> timeframe label -> deque of (price,size)
    bufs: HashMap<String, HashMap<&'static str, VecDeque<(Fp,Fp)>>>
}

impl Aggregator {
    pub fn new() -> Self { Self::default() }

    pub fn on_tick(&mut self, t: &RawTick) -> Vec<pb::PriceUpdate> {
        let e = self.bufs.entry(t.symbol.clone()).or_default();
        let mut out = Vec::new();
        for tf in TIMEFRAMES {
            let d = e.entry(tf.label).or_insert_with(VecDeque::new);
            d.push_back((t.price, t.size));
            while d.len() > tf.window { d.pop_front(); }
            let (mut px_sz, mut sz) = (Fp::zero(), Fp::zero());
            for (p,s) in d.iter() {
                px_sz = px_sz + (*p * *s);
                sz = sz + *s;
            }
            let vwap = if sz.0 != 0 { (px_sz / sz).to_string() } else { t.price.to_string() };
            let cumv = sz.to_string();
            out.push(pb::PriceUpdate{
                symbol: t.symbol.clone(),
                venue: t.venue.clone(),
                price: vwap,
                size: cumv,
                ts: t.ts.format(&time::format_description::well_known::Rfc3339).unwrap_or_else(|_| String::new()),
            });
        }
        out
    }
}
