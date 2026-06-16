use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use std::sync::Arc;

use crate::{
    apis::{self, configuration::Configuration, weather_forecast_apis_api},
    application::use_cases::{
        ServiceError, customer_service::CustomerService, order_service::OrderService,
    },
    domain::{
        customer::{NewCustomer, UpdateCustomer},
        order::{NewOrder, UpdateOrder},
    },
};

use super::dto::{
    CreateCustomerRequest, CreateOrderRequest, CustomerResponse, ErrorResponse, HealthResponse,
    OrderResponse, UpdateCustomerRequest, UpdateOrderRequest, WeatherForecastQuery,
};

#[derive(Clone)]
pub struct AppState {
    pub customer_service: CustomerService,
    pub order_service: OrderService,
    pub weather_configuration: Arc<Configuration>,
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "Application is healthy", body = HealthResponse)
    )
)]
pub async fn healthcheck() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
    })
}

#[utoipa::path(
    post,
    path = "/customers",
    tag = "customers",
    request_body = CreateCustomerRequest,
    responses(
        (status = 201, description = "Customer created", body = CustomerResponse),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn create_customer(
    State(state): State<AppState>,
    Json(payload): Json<CreateCustomerRequest>,
) -> Result<(StatusCode, Json<CustomerResponse>), (StatusCode, Json<ErrorResponse>)> {
    let customer = state
        .customer_service
        .create(NewCustomer {
            name: payload.name,
            email: payload.email,
        })
        .await
        .map_err(map_service_error)?;

    Ok((StatusCode::CREATED, Json(customer.into())))
}

#[utoipa::path(
    get,
    path = "/customers",
    tag = "customers",
    responses(
        (status = 200, description = "Customers listed", body = [CustomerResponse]),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_customers(
    State(state): State<AppState>,
) -> Result<Json<Vec<CustomerResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let customers = state
        .customer_service
        .list()
        .await
        .map_err(map_service_error)?;

    Ok(Json(customers.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    get,
    path = "/customers/{id}",
    tag = "customers",
    params(
        ("id" = i32, Path, description = "Customer id")
    ),
    responses(
        (status = 200, description = "Customer found", body = CustomerResponse),
        (status = 404, description = "Customer not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_customer_by_id(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<CustomerResponse>, (StatusCode, Json<ErrorResponse>)> {
    let customer = state
        .customer_service
        .find_by_id(id)
        .await
        .map_err(map_service_error)?
        .ok_or_else(|| not_found("customer not found"))?;

    // `impl From<Customer> for CustomerResponse` allows `into()` to convert the domain type into the API response type.
    Ok(Json(customer.into()))
}

#[utoipa::path(
    put,
    path = "/customers/{id}",
    tag = "customers",
    params(
        ("id" = i32, Path, description = "Customer id")
    ),
    request_body = UpdateCustomerRequest,
    responses(
        (status = 200, description = "Customer updated", body = CustomerResponse),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 404, description = "Customer not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn update_customer(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateCustomerRequest>,
) -> Result<Json<CustomerResponse>, (StatusCode, Json<ErrorResponse>)> {
    let customer = state
        .customer_service
        .update(
            id,
            UpdateCustomer {
                name: payload.name,
                email: payload.email,
            },
        )
        .await
        .map_err(map_service_error)?
        .ok_or_else(|| not_found("customer not found"))?;

    Ok(Json(customer.into()))
}

#[utoipa::path(
    delete,
    path = "/customers/{id}",
    tag = "customers",
    params(
        ("id" = i32, Path, description = "Customer id")
    ),
    responses(
        (status = 204, description = "Customer deleted"),
        (status = 404, description = "Customer not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn delete_customer(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let deleted = state
        .customer_service
        .delete(id)
        .await
        .map_err(map_service_error)?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found("customer not found"))
    }
}

#[utoipa::path(
    post,
    path = "/orders",
    tag = "orders",
    request_body = CreateOrderRequest,
    responses(
        (status = 201, description = "Order created", body = OrderResponse),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn create_order(
    State(state): State<AppState>,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<(StatusCode, Json<OrderResponse>), (StatusCode, Json<ErrorResponse>)> {
    let order = state
        .order_service
        .create(NewOrder {
            total: payload.total,
            customer_id: payload.customer_id,
        })
        .await
        .map_err(map_service_error)?;

    Ok((StatusCode::CREATED, Json(order.into())))
}

#[utoipa::path(
    get,
    path = "/orders",
    tag = "orders",
    responses(
        (status = 200, description = "Orders listed", body = [OrderResponse]),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_orders(
    State(state): State<AppState>,
) -> Result<Json<Vec<OrderResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let orders = state
        .order_service
        .list()
        .await
        .map_err(map_service_error)?;

    Ok(Json(orders.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    get,
    path = "/orders/{id}",
    tag = "orders",
    params(
        ("id" = i32, Path, description = "Order id")
    ),
    responses(
        (status = 200, description = "Order found", body = OrderResponse),
        (status = 404, description = "Order not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_order_by_id(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<OrderResponse>, (StatusCode, Json<ErrorResponse>)> {
    let order = state
        .order_service
        .find_by_id(id)
        .await
        .map_err(map_service_error)?
        .ok_or_else(|| not_found("order not found"))?;

    Ok(Json(order.into()))
}

#[utoipa::path(
    put,
    path = "/orders/{id}",
    tag = "orders",
    params(
        ("id" = i32, Path, description = "Order id")
    ),
    request_body = UpdateOrderRequest,
    responses(
        (status = 200, description = "Order updated", body = OrderResponse),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 404, description = "Order not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn update_order(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateOrderRequest>,
) -> Result<Json<OrderResponse>, (StatusCode, Json<ErrorResponse>)> {
    let order = state
        .order_service
        .update(
            id,
            UpdateOrder {
                total: payload.total,
                customer_id: payload.customer_id,
            },
        )
        .await
        .map_err(map_service_error)?
        .ok_or_else(|| not_found("order not found"))?;

    Ok(Json(order.into()))
}

#[utoipa::path(
    delete,
    path = "/orders/{id}",
    tag = "orders",
    params(
        ("id" = i32, Path, description = "Order id")
    ),
    responses(
        (status = 204, description = "Order deleted"),
        (status = 404, description = "Order not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn delete_order(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let deleted = state
        .order_service
        .delete(id)
        .await
        .map_err(map_service_error)?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found("order not found"))
    }
}

#[utoipa::path(
    get,
    path = "/weather/forecast",
    tag = "weather",
    params(
        WeatherForecastQuery
    ),
    responses(
        (status = 200, description = "Weather forecast fetched", body = serde_json::Value),
        (status = 502, description = "Failed to fetch weather forecast", body = ErrorResponse)
    )
)]
pub async fn weather_forecast(
    State(state): State<AppState>,
    Query(query): Query<WeatherForecastQuery>,
) -> Result<Json<crate::models::V1ForecastGet200Response>, (StatusCode, Json<ErrorResponse>)> {
    let latitude = query.latitude.to_string();
    let longitude = query.longitude.to_string();

    let response = weather_forecast_apis_api::v1_forecast_get(
        &state.weather_configuration,
        &latitude,
        &longitude,
        Some(vec![
            "temperature_2m".to_string(),
            "relative_humidity_2m".to_string(),
            "wind_speed_10m".to_string(),
        ]),
        None,
        Some(vec![
            "temperature_2m".to_string(),
            "wind_speed_10m".to_string(),
        ]),
        None,
        None,
        None,
        None,
        None,
        None,
        Some("auto"),
        None,
        Some(1),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    )
    .await
    .map_err(map_forecast_error)?;

    Ok(Json(response))
}

fn not_found(message: &str) -> (StatusCode, Json<ErrorResponse>) {
    (
        StatusCode::NOT_FOUND,
        Json(ErrorResponse {
            message: message.to_string(),
        }),
    )
}

fn map_service_error(err: ServiceError) -> (StatusCode, Json<ErrorResponse>) {
    match err {
        ServiceError::Validation(_) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                message: "invalid request".to_string(),
            }),
        ),
        ServiceError::Repository(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                message: "internal server error".to_string(),
            }),
        ),
    }
}

fn map_forecast_error(
    err: apis::Error<weather_forecast_apis_api::V1ForecastGetError>,
) -> (StatusCode, Json<ErrorResponse>) {
    let _ = err;

    (
        StatusCode::BAD_GATEWAY,
        Json(ErrorResponse {
            message: "failed to fetch weather forecast".to_string(),
        }),
    )
}
