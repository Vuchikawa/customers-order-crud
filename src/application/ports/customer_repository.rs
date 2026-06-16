use async_trait::async_trait;

use crate::{
    application::ports::RepositoryError,
    domain::customer::{Customer, NewCustomer, UpdateCustomer},
};

#[async_trait]
pub trait CustomerRepository: Send + Sync {
    // Ports define contracts: functions that adapters must implement.
    async fn create(&self, payload: NewCustomer) -> Result<Customer, RepositoryError>;
    async fn list(&self) -> Result<Vec<Customer>, RepositoryError>;
    async fn find_by_id(&self, id: i32) -> Result<Option<Customer>, RepositoryError>;
    async fn update(
        &self,
        id: i32,
        payload: UpdateCustomer,
    ) -> Result<Option<Customer>, RepositoryError>;
    async fn delete(&self, id: i32) -> Result<bool, RepositoryError>;
}
