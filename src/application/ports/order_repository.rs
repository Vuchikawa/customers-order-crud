use async_trait::async_trait;

use crate::{
    application::ports::RepositoryError,
    domain::order::{NewOrder, Order, UpdateOrder},
};

#[async_trait]
pub trait OrderRepository: Send + Sync {
    async fn create(&self, payload: NewOrder) -> Result<Order, RepositoryError>;
    async fn list(&self) -> Result<Vec<Order>, RepositoryError>;
    async fn find_by_id(&self, id: i32) -> Result<Option<Order>, RepositoryError>;
    async fn update(&self, id: i32, payload: UpdateOrder)
    -> Result<Option<Order>, RepositoryError>;
    async fn delete(&self, id: i32) -> Result<bool, RepositoryError>;
}
