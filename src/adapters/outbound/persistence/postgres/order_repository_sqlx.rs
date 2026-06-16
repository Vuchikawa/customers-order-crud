use async_trait::async_trait;
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use sqlx::{FromRow, Pool, Postgres};

use crate::{
    application::ports::{RepositoryError, order_repository::OrderRepository},
    domain::order::{NewOrder, Order, UpdateOrder},
};

#[derive(Debug, Clone)]
pub struct OrderRepositorySqlx {
    pool: Pool<Postgres>,
}

#[derive(Debug, FromRow)]
struct OrderRow {
    id: i32,
    order_date: NaiveDateTime,
    total: Decimal,
    customer_id: i32,
}

impl From<OrderRow> for Order {
    fn from(value: OrderRow) -> Self {
        Self {
            id: value.id,
            order_date: value.order_date,
            total: value.total,
            customer_id: value.customer_id,
        }
    }
}

impl OrderRepositorySqlx {
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl OrderRepository for OrderRepositorySqlx {
    async fn create(&self, payload: NewOrder) -> Result<Order, RepositoryError> {
        let row = sqlx::query_as::<_, OrderRow>(
            r#"
			INSERT INTO orders (total, customer_id)
			VALUES ($1, $2)
			RETURNING id, order_date, total, customer_id
			"#,
        )
        .bind(payload.total)
        .bind(payload.customer_id)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        Ok(row.into())
    }

    async fn list(&self) -> Result<Vec<Order>, RepositoryError> {
        let rows = sqlx::query_as::<_, OrderRow>(
            r#"
			SELECT id, order_date, total, customer_id
			FROM orders
			ORDER BY id
			"#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn find_by_id(&self, id: i32) -> Result<Option<Order>, RepositoryError> {
        let row = sqlx::query_as::<_, OrderRow>(
            r#"
			SELECT id, order_date, total, customer_id
			FROM orders
			WHERE id = $1
			"#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        Ok(row.map(Into::into))
    }

    async fn update(
        &self,
        id: i32,
        payload: UpdateOrder,
    ) -> Result<Option<Order>, RepositoryError> {
        let row = sqlx::query_as::<_, OrderRow>(
            r#"
			UPDATE orders
			SET total = $1,
				customer_id = $2
			WHERE id = $3
			RETURNING id, order_date, total, customer_id
			"#,
        )
        .bind(payload.total)
        .bind(payload.customer_id)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        Ok(row.map(Into::into))
    }

    async fn delete(&self, id: i32) -> Result<bool, RepositoryError> {
        let result = sqlx::query(
            r#"
			DELETE FROM orders
			WHERE id = $1
			"#,
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_err)?;

        Ok(result.rows_affected() > 0)
    }
}

fn map_sqlx_err(err: sqlx::Error) -> RepositoryError {
    RepositoryError::new(err.to_string())
}
