pub mod in_memory;
pub mod postgres;
pub mod projection;
pub mod snapshot;
pub mod plugins;

use async_trait::async_trait;
use oxide_types::{Aggregate, EntityId, EventMetadata};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use crate::projection::ProjectionManager;
use crate::snapshot::SnapshotStore;
use crate::plugins::PluginManager;

#[derive(Error, Debug)]
pub enum OxideError {
    #[error("Event store error: {0}")]
    StoreError(String),
    #[error("Aggregate not found")]
    NotFound,
    #[error("Concurrency error: expected version {expected}, found {found}")]
    ConcurrencyError { expected: u64, found: u64 },
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    #[error("Projection error: {0}")]
    ProjectionError(String),
    #[error("Snapshot error: {0}")]
    SnapshotError(String),
    #[error("Plugin error: {0}")]
    PluginError(String),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EventEnvelope<E> {
    pub metadata: EventMetadata,
    pub event: E,
}

#[async_trait]
pub trait EventStore<A: Aggregate>: Send + Sync {
    async fn load(&self, id: &EntityId) -> Result<Vec<EventEnvelope<A::Event>>, OxideError>;
    async fn load_from_version(&self, id: &EntityId, version: u64) -> Result<Vec<EventEnvelope<A::Event>>, OxideError>;
    async fn append(&self, id: &EntityId, events: Vec<A::Event>, expected_version: u64) -> Result<Vec<EventEnvelope<A::Event>>, OxideError>;
}

pub struct Repository<A: Aggregate, S: EventStore<A>> {
    store: S,
    projection_manager: Option<ProjectionManager<A>>,
    snapshot_store: Option<Box<dyn SnapshotStore<A>>>,
    plugin_manager: Option<PluginManager<A>>,
    snapshot_interval: u64,
    _phantom: std::marker::PhantomData<A>,
}

impl<A, S> Repository<A, S> 
where 
    A: Aggregate + Default + Clone + 'static, 
    S: EventStore<A> 
{
    pub fn new(store: S) -> Self {
        Self {
            store,
            projection_manager: None,
            snapshot_store: None,
            plugin_manager: None,
            snapshot_interval: 100,
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn with_projections(mut self, manager: ProjectionManager<A>) -> Self {
        self.projection_manager = Some(manager);
        self
    }

    pub fn with_snapshots<SS: SnapshotStore<A> + 'static>(mut self, store: SS, interval: u64) -> Self {
        self.snapshot_store = Some(Box::new(store));
        self.snapshot_interval = interval;
        self
    }

    pub fn with_plugins(mut self, manager: PluginManager<A>) -> Self {
        self.plugin_manager = Some(manager);
        self
    }

    pub async fn get(&self, id: &EntityId) -> Result<(A, u64), OxideError> {
        let (mut aggregate, mut version) = if let Some(ref snapshot_store) = self.snapshot_store {
            snapshot_store.load(id).await?.unwrap_or_else(|| (A::default(), 0))
        } else {
            (A::default(), 0)
        };

        let events = self.store.load_from_version(id, version).await?;
        
        for envelope in &events {
            aggregate.apply(envelope.event.clone());
            version = envelope.metadata.version;
        }

        if version == 0 && events.is_empty() {
            return Err(OxideError::NotFound);
        }

        Ok((aggregate, version))
    }

    pub async fn save(&mut self, id: &EntityId, events: Vec<A::Event>, expected_version: u64) -> Result<(), OxideError> {
        let envelopes = self.store.append(id, events, expected_version).await?;
        
        if let Some(ref snapshot_store) = self.snapshot_store {
            let (aggregate, version) = self.get(id).await?;

            if version % self.snapshot_interval == 0 {
                snapshot_store.save(id, &aggregate, version).await?;
            }
        }

        if let Some(ref manager) = self.projection_manager {
            for envelope in &envelopes {
                manager.notify(envelope).await?;
            }
        }

        if let Some(ref mut manager) = self.plugin_manager {
            for envelope in &envelopes {
                manager.run_plugins(envelope)?;
            }
        }
        
        Ok(())
    }
}
