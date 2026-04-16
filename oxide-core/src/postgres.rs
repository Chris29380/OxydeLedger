use async_trait::async_trait;
use sqlx::{PgPool, Row};
use crate::{EventStore, EventEnvelope, OxideError};
use oxide_types::{Aggregate, EntityId, EventMetadata};
use chrono::Utc;
use serde_json;

pub struct PostgresEventStore {
    pool: PgPool,
}

impl PostgresEventStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn init(&self) -> Result<(), OxideError> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS events (
                id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
                aggregate_id UUID NOT NULL,
                aggregate_type TEXT NOT NULL,
                version BIGINT NOT NULL,
                data JSONB NOT NULL,
                metadata JSONB NOT NULL,
                created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                UNIQUE (aggregate_id, version)
            );
            "#
        )
        .execute(&self.pool)
        .await
        .map_err(|e| OxideError::StoreError(e.to_string()))?;

        Ok(())
    }
}

#[async_trait]
impl<A: Aggregate> EventStore<A> for PostgresEventStore 
where 
    A::Event: Send + Sync + for<'de> serde::Deserialize<'de> + serde::Serialize + 'static,
{
    async fn load(&self, id: &EntityId) -> Result<Vec<EventEnvelope<A::Event>>, OxideError> {
        <Self as EventStore<A>>::load_from_version(self, id, 0).await
    }

    async fn load_from_version(&self, id: &EntityId, version: u64) -> Result<Vec<EventEnvelope<A::Event>>, OxideError> {
        let rows = sqlx::query(
            "SELECT data, metadata FROM events WHERE aggregate_id = $1 AND version > $2 ORDER BY version ASC"
        )
        .bind(id.0)
        .bind(version as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| OxideError::StoreError(e.to_string()))?;

        let mut envelopes = Vec::new();
        for row in rows {
            let data: serde_json::Value = row.get("data");
            let metadata: serde_json::Value = row.get("metadata");

            let event: A::Event = serde_json::from_value(data)?;
            let metadata: EventMetadata = serde_json::from_value(metadata)?;

            envelopes.push(EventEnvelope { metadata, event });
        }

        Ok(envelopes)
    }

    async fn append(&self, id: &EntityId, events: Vec<A::Event>, expected_version: u64) -> Result<Vec<EventEnvelope<A::Event>>, OxideError> {
        let mut tx = self.pool.begin().await.map_err(|e| OxideError::StoreError(e.to_string()))?;

        let current_version: i64 = sqlx::query("SELECT COALESCE(MAX(version), 0) FROM events WHERE aggregate_id = $1")
            .bind(id.0)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| OxideError::StoreError(e.to_string()))?
            .get(0);

        if current_version as u64 != expected_version {
            return Err(OxideError::ConcurrencyError {
                expected: expected_version,
                found: current_version as u64,
            });
        }

        let mut next_version = expected_version + 1;
        let mut new_envelopes = Vec::new();
        for event in events {
            let metadata = EventMetadata {
                timestamp: Utc::now(),
                aggregate_id: id.clone(),
                version: next_version,
            };

            sqlx::query(
                "INSERT INTO events (aggregate_id, aggregate_type, version, data, metadata) VALUES ($1, $2, $3, $4, $5)"
            )
            .bind(id.0)
            .bind(A::aggregate_type())
            .bind(next_version as i64)
            .bind(serde_json::to_value(&event)?)
            .bind(serde_json::to_value(&metadata)?)
            .execute(&mut *tx)
            .await
            .map_err(|e| OxideError::StoreError(e.to_string()))?;

            new_envelopes.push(EventEnvelope { metadata, event });
            next_version += 1;
        }

        tx.commit().await.map_err(|e| OxideError::StoreError(e.to_string()))?;
        Ok(new_envelopes)
    }
}
