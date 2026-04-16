use async_trait::async_trait;
use oxide_types::{Aggregate, EntityId};
use crate::OxideError;

#[async_trait]
pub trait SnapshotStore<A: Aggregate>: Send + Sync {
    async fn load(&self, id: &EntityId) -> Result<Option<(A, u64)>, OxideError>;
    async fn save(&self, id: &EntityId, aggregate: &A, version: u64) -> Result<(), OxideError>;
}

pub struct InMemorySnapshotStore<A: Aggregate> {
    snapshots: std::sync::Arc<tokio::sync::RwLock<std::collections::HashMap<String, (A, u64)>>>,
}

impl<A: Aggregate> Default for InMemorySnapshotStore<A> {
    fn default() -> Self {
        Self {
            snapshots: std::sync::Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
        }
    }
}

#[async_trait]
impl<A: Aggregate> SnapshotStore<A> for InMemorySnapshotStore<A> 
where 
    A: Clone + Send + Sync 
{
    async fn load(&self, id: &EntityId) -> Result<Option<(A, u64)>, OxideError> {
        let snapshots = self.snapshots.read().await;
        Ok(snapshots.get(&id.0.to_string()).cloned())
    }

    async fn save(&self, id: &EntityId, aggregate: &A, version: u64) -> Result<(), OxideError> {
        let mut snapshots = self.snapshots.write().await;
        snapshots.insert(id.0.to_string(), (aggregate.clone(), version));
        Ok(())
    }
}
