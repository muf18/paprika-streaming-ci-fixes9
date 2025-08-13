pub mod pb {
    include!(concat!(env!("OUT_DIR"), "/paprika.stream.rs"));
}
pub use pb::paprika::stream as types;
pub use types::{PriceUpdate, Candle, Subscribe, Ack};
