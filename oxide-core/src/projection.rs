use async_trait::async_trait;
use crate::EventEnvelope;
use oxide_types::Aggregate;

#[async_trait]
pub trait Projection<A: Aggregate>: Send + Sync {
    async fn handle(&self, envelope: &EventEnvelope<A::Event>) -> Result<(), crate::OxideError>;
}

pub struct ProjectionManager<A: Aggregate> {
    projections: Vec<Box<dyn Projection<A>>>,
}

impl<A: Aggregate> ProjectionManager<A> {
    pub fn new() -> Self {
        Self { projections: Vec::new() }
    }

    pub fn add_projection<P: Projection<A> + 'static>(&mut self, projection: P) {
        self.projections.push(Box::new(projection));
    }

    pub async fn notify(&self, envelope: &EventEnvelope<A::Event>) -> Result<(), crate::OxideError> {
        for projection in &self.projections {
            projection.handle(envelope).await?;
        }
        Ok(())
    }
}
