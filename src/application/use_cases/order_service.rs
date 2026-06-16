use std::sync::Arc;

use rust_decimal::Decimal;

use crate::{
    application::{ports::order_repository::OrderRepository, use_cases::ServiceError},
    domain::order::{NewOrder, Order, UpdateOrder},
};

#[derive(Clone)]
pub struct OrderService {
    repository: Arc<dyn OrderRepository>,
}

impl OrderService {
    pub fn new(repository: Arc<dyn OrderRepository>) -> Self {
        Self { repository }
    }

    pub async fn create(&self, payload: NewOrder) -> Result<Order, ServiceError> {
        validate_order(&payload.total, payload.customer_id)?;
        let order = self.repository.create(payload).await?;
        Ok(order)
    }

    pub async fn list(&self) -> Result<Vec<Order>, ServiceError> {
        let orders = self.repository.list().await?;
        Ok(orders)
    }

    pub async fn find_by_id(&self, id: i32) -> Result<Option<Order>, ServiceError> {
        let order = self.repository.find_by_id(id).await?;
        Ok(order)
    }

    pub async fn update(
        &self,
        id: i32,
        payload: UpdateOrder,
    ) -> Result<Option<Order>, ServiceError> {
        validate_order(&payload.total, payload.customer_id)?;
        let order = self.repository.update(id, payload).await?;
        Ok(order)
    }

    pub async fn delete(&self, id: i32) -> Result<bool, ServiceError> {
        let deleted = self.repository.delete(id).await?;
        Ok(deleted)
    }
}

fn validate_order(total: &Decimal, customer_id: i32) -> Result<(), ServiceError> {
    if total <= &Decimal::ZERO {
        return Err(ServiceError::validation("total must be greater than zero"));
    }

    if customer_id <= 0 {
        return Err(ServiceError::validation(
            "customer_id must be greater than zero",
        ));
    }

    Ok(())
}
