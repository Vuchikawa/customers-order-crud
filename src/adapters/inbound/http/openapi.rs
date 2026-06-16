use utoipa::OpenApi;

use super::{
    dto::{
        CreateCustomerRequest, CreateOrderRequest, CustomerResponse, ErrorResponse, HealthResponse,
        OrderResponse, UpdateCustomerRequest, UpdateOrderRequest,
    },
    handlers,
};

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::healthcheck,
        handlers::create_customer,
        handlers::list_customers,
        handlers::get_customer_by_id,
        handlers::update_customer,
        handlers::delete_customer,
        handlers::create_order,
        handlers::list_orders,
        handlers::get_order_by_id,
        handlers::update_order,
        handlers::delete_order,
        handlers::weather_forecast
    ),
    components(
        schemas(
            HealthResponse,
            ErrorResponse,
            CreateCustomerRequest,
            UpdateCustomerRequest,
            CustomerResponse,
            CreateOrderRequest,
            UpdateOrderRequest,
            OrderResponse
        )
    ),
    tags(
        (name = "health", description = "Application health endpoints"),
        (name = "customers", description = "Customer management endpoints"),
        (name = "orders", description = "Order management endpoints"),
        (name = "weather", description = "Weather forecast endpoints")
    )
)]
pub struct ApiDoc;
