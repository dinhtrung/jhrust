//! OpenAPI/Swagger documentation configuration
//!
//! This module configures the OpenAPI specification for API documentation.
//! Available documentation endpoints:
//! - Swagger UI: /swagger-ui (served from static files, JHipster's custom UI with auth integration)
//! - Scalar UI: /scalar (alternative API documentation viewer)
//! - OpenAPI JSON: /v3/api-docs (Spring Boot compatible endpoint)

use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::OpenApi;

use crate::dto::*;
use crate::errors::ErrorResponse;
use crate::handlers;

/// API Documentation
#[derive(OpenApi)]
#[openapi(
    info(
        title = "jhrust API",
        description = "jhrust REST API documentation",
        version = "1.0.0",
        license(name = "Apache 2.0", url = "https://www.apache.org/licenses/LICENSE-2.0"),
        contact(
            name = "jhrust Team",
            email = "team@jhrust.com"
        )
    ),
    servers(
        (url = "http://localhost:8080", description = "Local development server")
    ),
    paths(
        // Health endpoint
        handlers::health::health_check,
        // Management endpoint
        handlers::management::info,
        // Account endpoints
        handlers::account::get_account,
        handlers::account::save_account,
        handlers::account::authenticate,
        handlers::account::change_password,
        // User management endpoints
        handlers::user::get_all_users,
        handlers::user::get_user,
        handlers::user::create_user,
        handlers::user::update_user_from_body,
        handlers::user::delete_user,
        handlers::user::get_authorities,
        handlers::currency::get_all,
                handlers::currency::get_one,
                handlers::currency::create,
                handlers::currency::update,
                handlers::currency::remove,
        handlers::wallet::get_all,
                handlers::wallet::get_one,
                handlers::wallet::create,
                handlers::wallet::update,
                handlers::wallet::remove,
        handlers::category::get_all,
                handlers::category::get_one,
                handlers::category::create,
                handlers::category::update,
                handlers::category::remove,
        handlers::event::get_all,
                handlers::event::get_one,
                handlers::event::create,
                handlers::event::update,
                handlers::event::remove,
        handlers::transaction::get_all,
                handlers::transaction::get_one,
                handlers::transaction::create,
                handlers::transaction::update,
                handlers::transaction::remove,
        handlers::budget::get_all,
                handlers::budget::get_one,
                handlers::budget::create,
                handlers::budget::update,
                handlers::budget::remove,
        handlers::recurring_transaction::get_all,
                handlers::recurring_transaction::get_one,
                handlers::recurring_transaction::create,
                handlers::recurring_transaction::update,
                handlers::recurring_transaction::remove,
        // jhipster-needle-add-openapi-path - JHipster will add OpenAPI paths here
    ),
    components(
        schemas(
            // Common schemas
            ErrorResponse,
            PageRequest,
            // User schemas
            UserDto,
            CreateUserDto,
            UpdateUserDto,
            handlers::account::SaveAccountRequest,
            handlers::account::LoginRequest,
            handlers::account::LoginResponse,
            handlers::account::ChangePasswordRequest,
            // Management schemas
            handlers::management::InfoResponse,
            // Health schemas
            HealthStatus,
            HealthComponent,
            HealthResponse,
            CurrencyDto,
                        CreateCurrencyDto,
                        UpdateCurrencyDto,
            WalletDto,
                        CreateWalletDto,
                        UpdateWalletDto,
            CategoryDto,
                        CreateCategoryDto,
                        UpdateCategoryDto,
            EventDto,
                        CreateEventDto,
                        UpdateEventDto,
            TransactionDto,
                        CreateTransactionDto,
                        UpdateTransactionDto,
            BudgetDto,
                        CreateBudgetDto,
                        UpdateBudgetDto,
            RecurringTransactionDto,
                        CreateRecurringTransactionDto,
                        UpdateRecurringTransactionDto,
            // jhipster-needle-add-openapi-schema - JHipster will add OpenAPI schemas here
        )
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "health", description = "Health check endpoints"),
        (name = "management", description = "Management/actuator endpoints"),
        (name = "account", description = "Account management endpoints"),
        (name = "authentication", description = "Authentication endpoints"),
        (name = "user-management", description = "User administration endpoints"),
        (name = "currencies", description = "Currency management endpoints"),
        (name = "wallets", description = "Wallet management endpoints"),
        (name = "categories", description = "Category management endpoints"),
        (name = "events", description = "Event management endpoints"),
        (name = "transactions", description = "Transaction management endpoints"),
        (name = "budgets", description = "Budget management endpoints"),
        (name = "recurring-transactions", description = "RecurringTransaction management endpoints"),
        // jhipster-needle-add-openapi-tag - JHipster will add OpenAPI tags here
    )
)]
pub struct ApiDoc;

/// Security scheme modifier for JWT Bearer authentication
struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.as_mut().unwrap();
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .description(Some("Enter your JWT token"))
                    .build(),
            ),
        );
    }
}

// Helper structs for documentation
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Health check status
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HealthStatus {
    /// Overall status (UP, DOWN)
    pub status: String,
}

/// Health component status
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HealthComponent {
    /// Component name
    pub name: String,
    /// Component status
    pub status: String,
    /// Additional details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

/// Health check response
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    /// Overall status
    pub status: String,
    /// Individual component statuses
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<HealthComponent>>,
}

// Track 1 Phase 1d (2026-05-11): assert ApiDoc::openapi() produces a doc
// with the expected paths registered and that SecurityAddon runs (its
// side effect is adding the bearer_auth scheme to components).
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_doc_registers_known_paths() {
        let doc = ApiDoc::openapi();
        // Pin at least one known endpoint so this test fails loudly if the
        // utoipa attribute macro silently drops paths during template churn.
        assert!(
            doc.paths.paths.contains_key("/api/health"),
            "/api/health missing from openapi paths; found: {:?}",
            doc.paths.paths.keys().collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_api_doc_security_addon_registers_bearer_auth_scheme() {
        // SecurityAddon's modify() is invoked as part of ApiDoc::openapi().
        // We verify the side effect (bearer_auth scheme present) rather than
        // calling modify() directly, which would couple the test to internals.
        let doc = ApiDoc::openapi();
        let components = doc
            .components
            .as_ref()
            .expect("components should be present");
        assert!(
            components.security_schemes.contains_key("bearer_auth"),
            "bearer_auth scheme missing; found: {:?}",
            components.security_schemes.keys().collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_api_doc_info_metadata_populated() {
        // The info section is templated from EJS — assert non-empty so
        // template typos that drop the macro args get caught.
        let doc = ApiDoc::openapi();
        assert!(!doc.info.title.is_empty());
        assert!(!doc.info.version.is_empty());
    }
}
