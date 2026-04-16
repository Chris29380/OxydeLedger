use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use async_trait::async_trait;
use crate::{EventStore, EventEnvelope, OxideError};
use oxide_types::{Aggregate, EntityId, EventMetadata};
use chrono::Utc;

pub struct InMemoryEventStore<A: Aggregate> {
    events: Arc<RwLock<HashMap<String, Vec<EventEnvelope<A::Event>>>>>,
}

impl<A: Aggregate> Default for InMemoryEventStore<A> {
    fn default() -> Self {
        Self {
            events: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[async_trait]
impl<A: Aggregate> EventStore<A> for InMemoryEventStore<A> 
where 
    A::Event: Clone + Send + Sync + 'static,
{
    async fn load(&self, id: &EntityId) -> Result<Vec<EventEnvelope<A::Event>>, OxideError> {
        <Self as EventStore<A>>::load_from_version(self, id, 0).await
    }

    async fn load_from_version(&self, id: &EntityId, version: u64) -> Result<Vec<EventEnvelope<A::Event>>, OxideError> {
        let events = self.events.read().await;
        let all_events = events.get(&id.0.to_string()).cloned().unwrap_or_default();
        Ok(all_events.into_iter().filter(|e| e.metadata.version > version).collect())
    }

    async fn append(&self, id: &EntityId, events: Vec<A::Event>, expected_version: u64) -> Result<Vec<EventEnvelope<A::Event>>, OxideError> {
        let mut all_events = self.events.write().await;
        let aggregate_events = all_events.entry(id.0.to_string()).or_insert_with(Vec::new);

        let current_version = aggregate_events.last().map(|e| e.metadata.version).unwrap_or(0);
        if current_version != expected_version {
            return Err(OxideError::ConcurrencyError {
                expected: expected_version,
                found: current_version,
            });
        }

        let mut next_version = current_version + 1;
        let mut new_envelopes = Vec::new();
        for event in events {
            let envelope = EventEnvelope {
                metadata: EventMetadata {
                    timestamp: Utc::now(),
                    aggregate_id: id.clone(),
                    version: next_version,
                },
                event,
            };
            aggregate_events.push(envelope.clone());
            new_envelopes.push(envelope);
            next_version += 1;
        }

        Ok(new_envelopes)
    }
}
