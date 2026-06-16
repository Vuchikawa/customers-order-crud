Study API written in Rust using hexagonal architecture, Axum, PostgreSQL, SQLx, utoipa, and Swagger UI.

## What this project demonstrates

- HTTP API with Axum.
- Separation between domain, use cases, ports, and adapters.
- PostgreSQL persistence with SQLx.
- Migrations executed on application startup.
- Error handling with `thiserror` and `anyhow`.
- OpenAPI documentation with `utoipa`.
- Swagger UI at `/swagger-ui`.
- External API consumption with Open-Meteo.
- Simple unit tests for use cases.

## Requirements

- Rust stable
- Docker and Docker Compose

## Configuration

Create a `.env` file from the example:

Default values:

```env
HOST=0.0.0.0
PORT=3000
DATABASE_URL=postgres://orders:orders@localhost:5432/orders
WEATHER_API_BASE_URL=https://api.open-meteo.com
RUST_LOG=info,sqlx=warn
```

## How to run

Start PostgreSQL:

```powershell
docker compose up -d
```

Run the application:

```powershell
cargo run
```

The API will be available at:

```text
http://localhost:3000
```

## API documentation

Swagger UI:

```text
http://localhost:3000/swagger-ui
```

OpenAPI JSON:

```text
http://localhost:3000/api-docs/openapi.json
```

## Main routes

```text
GET    /health
GET    /customers
POST   /customers
GET    /customers/:id
PUT    /customers/:id
DELETE /customers/:id
GET    /orders
POST   /orders
GET    /orders/:id
PUT    /orders/:id
DELETE /orders/:id
GET    /weather/forecast?latitude=-23.55&longitude=-46.63
```

## Tests and checks

```powershell
cargo test --all-targets
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
```

## Migrations

Migrations are stored in `migrations/` and run automatically when the application starts.

In a local environment, if an already applied migration is changed, SQLx may return a checksum error. To reset the development database:

```powershell
docker compose down -v
docker compose up -d
cargo run
```

Use this reset only in development, because it deletes the PostgreSQL volume data.
