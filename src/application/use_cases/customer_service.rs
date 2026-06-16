use std::sync::Arc;

use crate::{
    application::{ports::customer_repository::CustomerRepository, use_cases::ServiceError},
    domain::customer::{Customer, NewCustomer, UpdateCustomer},
};

#[derive(Clone)]
pub struct CustomerService {
    repository: Arc<dyn CustomerRepository>,
}

impl CustomerService {
    // Uses domain types and port contracts.
    pub fn new(repository: Arc<dyn CustomerRepository>) -> Self {
        Self { repository }
    }

    pub async fn create(&self, payload: NewCustomer) -> Result<Customer, ServiceError> {
        validate_customer(&payload)?;
        let customer = self.repository.create(payload).await?;
        Ok(customer)
    }

    pub async fn list(&self) -> Result<Vec<Customer>, ServiceError> {
        let customers = self.repository.list().await?;
        Ok(customers)
    }

    pub async fn find_by_id(&self, id: i32) -> Result<Option<Customer>, ServiceError> {
        let customer = self.repository.find_by_id(id).await?;
        Ok(customer)
    }

    pub async fn update(
        &self,
        id: i32,
        payload: UpdateCustomer,
    ) -> Result<Option<Customer>, ServiceError> {
        let customer_to_validate = NewCustomer {
            name: payload.name.clone(),
            email: payload.email.clone(),
        };

        validate_customer(&customer_to_validate)?;

        let customer = self.repository.update(id, payload).await?;
        Ok(customer)
    }

    pub async fn delete(&self, id: i32) -> Result<bool, ServiceError> {
        let deleted = self.repository.delete(id).await?;
        Ok(deleted)
    }
}

fn validate_customer(payload: &NewCustomer) -> Result<(), ServiceError> {
    if payload.name.trim().is_empty() {
        return Err(ServiceError::validation("name is required"));
    }

    if payload.email.trim().is_empty() || !payload.email.contains('@') {
        return Err(ServiceError::validation("email must be valid"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;

    use crate::application::ports::RepositoryError;

    struct FakeCustomerRepository;

    #[async_trait]
    impl CustomerRepository for FakeCustomerRepository {
        // The port contract lets tests replace the real repository with an in-memory version.
        async fn create(&self, payload: NewCustomer) -> Result<Customer, RepositoryError> {
            Ok(Customer {
                id: 1,
                name: payload.name,
                email: payload.email,
            })
        }

        async fn list(&self) -> Result<Vec<Customer>, RepositoryError> {
            Ok(Vec::new())
        }

        async fn find_by_id(&self, _id: i32) -> Result<Option<Customer>, RepositoryError> {
            Ok(None)
        }

        async fn update(
            &self,
            _id: i32,
            _payload: UpdateCustomer,
        ) -> Result<Option<Customer>, RepositoryError> {
            Ok(None)
        }

        async fn delete(&self, _id: i32) -> Result<bool, RepositoryError> {
            Ok(false)
        }
    }

    fn service() -> CustomerService {
        CustomerService::new(Arc::new(FakeCustomerRepository))
    }

    #[tokio::test]
    async fn create_returns_customer_when_payload_is_valid() {
        let result = service()
            .create(NewCustomer {
                name: "Jane Doe".to_string(),
                email: "jane@example.com".to_string(),
            })
            .await;

        let customer = result.expect("valid customer should be created");

        assert_eq!(customer.id, 1);
        assert_eq!(customer.name, "Jane Doe");
        assert_eq!(customer.email, "jane@example.com");
    }

    #[tokio::test]
    async fn create_returns_validation_error_when_name_is_empty() {
        let result = service()
            .create(NewCustomer {
                name: "   ".to_string(),
                email: "jane@example.com".to_string(),
            })
            .await;

        assert!(
            matches!(result, Err(ServiceError::Validation(message)) if message == "name is required")
        );
    }

    #[tokio::test]
    async fn create_returns_validation_error_when_email_is_invalid() {
        let result = service()
            .create(NewCustomer {
                name: "Jane Doe".to_string(),
                email: "invalid-email".to_string(),
            })
            .await;

        assert!(
            matches!(result, Err(ServiceError::Validation(message)) if message == "email must be valid")
        );
    }
}
