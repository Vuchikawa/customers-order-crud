mod adapters;
mod application;
mod config;
mod domain;

pub use adapters::outbound::external_api::open_meteo::{apis, models};

use std::sync::Arc;

use adapters::{
    inbound::http::{handlers::AppState, routes::create_router},
    outbound::persistence::postgres::{
        connection::{create_pool, run_migrations},
        customer_repository_sqlx::CustomerRepositorySqlx,
        order_repository_sqlx::OrderRepositorySqlx,
    },
};
use anyhow::Result;
use apis::configuration::Configuration;
use application::use_cases::{customer_service::CustomerService, order_service::OrderService};
use config::AppConfig;
use tokio::net::TcpListener;
use tracing::info;
use tracing_appender::rolling;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    let config = AppConfig::from_env()?;

    // Builds an `EnvFilter` from the `RUST_LOG` environment variable, or uses the configured fallback.
    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| config.log_filter.clone().into());

    let file_appender = rolling::never(".", "app.log");
    let (json_writer, _json_guard) = tracing_appender::non_blocking(file_appender);

    let text_layer = fmt::layer().pretty();
    let json_layer = fmt::layer()
        .json()
        .flatten_event(true)
        .with_current_span(true)
        .with_span_list(true)
        .with_writer(json_writer);

    tracing_subscriber::registry()
        .with(env_filter)
        .with(text_layer)
        .with(json_layer)
        .init();

    let pool = create_pool(&config.database_url).await?;
    run_migrations(&pool).await?;

    let customer_repository = Arc::new(CustomerRepositorySqlx::new(pool.clone()));
    let order_repository = Arc::new(OrderRepositorySqlx::new(pool.clone()));
    let weather_configuration = Arc::new(Configuration {
        base_path: config.weather_api_base_url.clone(),
        // `..` copies or moves the remaining unassigned fields from an existing instance.
        // It is similar to object spread syntax in JavaScript, and is also used in Rust ranges such as `&array[1..4]`.
        ..Configuration::default()
    });

    let app_state = AppState {
        // The services receive repositories wrapped in `Arc` so they can be shared safely across concurrent requests.
        customer_service: CustomerService::new(customer_repository),
        order_service: OrderService::new(order_repository),
        weather_configuration,
    };

    let app = create_router(app_state);

    let addr = config.bind_address();

    info!("listening on {}", addr);
    // Axum server example: https://docs.rs/axum/latest/axum/
    let listener = TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/*
fn threading_comparative_with_app_state() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        // Clones the `Arc` pointer for each thread.
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            // Locks the mutex to acquire safe mutable access.
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
            // The lock is dropped and released automatically when `num` goes out of scope.
        });
        handles.push(handle);
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("Result: {}", *counter.lock().unwrap());
}
*/
