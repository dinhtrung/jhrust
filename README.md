# jhrust

> **Non-profit, learning-only project.** jhrust is a personal study clone of the Money Lover
> app (moneylover.me), built purely to learn JHipster with the Rust blueprint (Axum + MongoDB).
> It is not affiliated with, endorsed by or connected to Money Lover; it is not offered for
> commercial use, sale or as a hosted service. Money Lover and its marks belong to their owner.

This application was generated using JHipster 9.5.0 with the Rust blueprint.

## Technology Stack

- **Web Framework**: [Axum](https://github.com/tokio-rs/axum)
- **Database**: MongoDB with [mongodb](https://docs.rs/mongodb) driver
- **Runtime**: [Tokio](https://tokio.rs/)
- **Authentication**: JWT
- **Monitoring**: Prometheus metrics

## Development

### Prerequisites

- Rust 1.75 or later
- Diesel CLI: `cargo install diesel_cli --no-default-features --features sqlite`

### Setup

1. Review the generated `.env` (created with working defaults including a CSPRNG-generated `JWT_SECRET`):

   ```bash
   $EDITOR .env
   ```

   `.env.example` is the sanitized template suitable for committing to git; copying it onto `.env` will replace the working `JWT_SECRET` with a sentinel placeholder that the application refuses to start with until you set a real value.

2. Start the application:

   ```bash
   cargo run
   ```

   The runtime auto-creates the SQLite directory under `target/db/` and runs Diesel migrations on startup, so the first run needs no extra steps. After adding new entities with `jhipster-rust entity <Name>`, run `diesel migration run` from the project root to update `server/src/db/schema.rs` before the next build.

The server will start at `http://localhost:8080`.

### Available Endpoints

- `GET /api/health` - Health check
- `GET /api/users` - List users (authenticated)
- `GET /api/account` - Get current user account (authenticated)
- `POST /api/authenticate` - Login

## Building for Production

```bash
cargo build --release
```

## Docker

Build and run with Docker:

```bash
docker build -t jhrust .
docker run -p 8080:8080 jhrust
```

## Testing

```bash
cargo test
```

## CI/CD

Generate CI/CD configuration for your project:

```bash
jhipster-rust ci-cd
```

This supports:

- **GitHub Actions** - `.github/workflows/main.yml`
- **GitLab CI** - `.gitlab-ci.yml`

### Running CI Locally

You can run GitHub Actions locally using [act](https://github.com/nektos/act):

```bash
# Install act (macOS)
brew install act

# Run the workflow
act push --container-architecture linux/amd64
```

See [CI/CD Documentation](docs/CI_CD.md) for more details.

## Project Structure

```
.
├── Cargo.toml              # Workspace manifest
├── diesel.toml             # Diesel configuration
├── migrations/             # Database migrations
└── server/
    ├── Cargo.toml          # Server crate manifest
    └── src/
        ├── main.rs         # Application entry point
        ├── lib.rs          # Library root
        ├── config/         # Configuration
        ├── db/             # Database connection
        ├── models/         # Diesel models
        ├── handlers/       # Axum route handlers
        ├── services/       # Business logic
        ├── middleware/     # Middleware (auth, etc.)
        ├── errors/         # Error types
        └── dto/            # Data transfer objects
```

## Documentation

Detailed documentation is available in the `docs/` directory:

- [Configuration Reference](docs/CONFIG.md) - All environment variables, external config, and production checklist
- [CI/CD Integration](docs/CI_CD.md) - GitHub Actions, GitLab CI, running locally with act
- [Docker Integration](docs/DOCKER.md) - Container configuration and deployment
- [Testing Guide](docs/TESTING.md) - Unit tests, integration tests, and test utilities
- [Security Guide](docs/SECURITY.md) - Authentication, authorization, and security best practices
- [Entity Generation](docs/ENTITY_GENERATION.md) - Adding new entities to your application
- [OpenAPI/Swagger](docs/OPENAPI.md) - API documentation and Swagger UI
- [MongoDB Setup](docs/MONGODB.md) - Database configuration and management
- [Prometheus Metrics](docs/PROMETHEUS.md) - Monitoring and metrics collection
- [Static File Hosting](docs/STATIC_HOSTING.md) - Serving frontend assets
