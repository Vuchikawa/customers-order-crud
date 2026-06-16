use axum::{Router, routing::get};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use super::{
    handlers::{
        AppState, create_customer, create_order, delete_customer, delete_order, get_customer_by_id,
        get_order_by_id, healthcheck, list_customers, list_orders, update_customer, update_order,
        weather_forecast,
    },
    openapi::ApiDoc,
};

pub fn create_router(state: AppState) -> Router {
    // Axum router example: https://docs.rs/axum/latest/axum/
    Router::new()
        .route("/health", get(healthcheck))
        .route("/weather/forecast", get(weather_forecast))
        .route("/customers", get(list_customers).post(create_customer))
        .route(
            "/customers/:id",
            get(get_customer_by_id)
                .put(update_customer)
                .delete(delete_customer),
        )
        .route("/orders", get(list_orders).post(create_order))
        .route(
            "/orders/:id",
            get(get_order_by_id).put(update_order).delete(delete_order),
        )
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .with_state(state)
}
