pub mod account;

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityId(pub Uuid);

impl EntityId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadata {
    pub timestamp: DateTime<Utc>,
    pub aggregate_id: EntityId,
    pub version: u64,
}

pub trait Aggregate: Serialize + for<'de> Deserialize<'de> {
    type Event: Serialize + for<'de> Deserialize<'de> + Clone;
    type Error;

    fn aggregate_type() -> &'static str;
    fn apply(&mut self, event: Self::Event);
}
