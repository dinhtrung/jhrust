use axum::{routing::get, extract::State, Json, Router};
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;

/// Application info response for JHipster UI
#[derive(Debug, Serialize, ToSchema)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub struct InfoResponse {
    /// Display ribbon indicator on profiles
    pub display_ribbon_on_profiles: String,
    /// Currently active profiles
    #[serde(rename = "activeProfiles")]
    pub active_profiles: Vec<String>,
}

/// Management routes
pub fn routes() -> Router<AppState> {
    Router::new().route("/info", get(info))
}

/// Get application info
///
/// Returns application metadata for JHipster UI ribbon and profile display.
#[utoipa::path(
    get,
    path = "/management/info",
    tag = "management",
    responses(
        (status = 200, description = "Application info", body = InfoResponse)
    )
)]
pub async fn info(State(state): State<AppState>) -> Json<InfoResponse> {
    // Use APP_PROFILE if set (Consul config profile), otherwise fall back to APP_ENV
    let profile = std::env::var("APP_PROFILE")
        .unwrap_or_else(|_| state.config.app_env.clone());

    // Map common environment names to JHipster profile names
    let normalized = match profile.as_str() {
        "production" => "prod".to_string(),
        "development" => "dev".to_string(),
        other => other.to_string(),
    };

    // Determine active profiles based on environment
    let mut active_profiles = vec![normalized.clone()];
    // Include api-docs profile when not in production (enables Swagger UI link in Angular navbar)
    if normalized != "prod" {
        active_profiles.push("api-docs".to_string());
    }

    Json(InfoResponse {
        // Always "dev" — the Angular ribbon only shows when this value appears in activeProfiles.
        // In production, activeProfiles contains "prod" (not "dev"), so no ribbon is displayed.
        display_ribbon_on_profiles: "dev".to_string(),
        active_profiles,
    })
}

// Track 1 Phase 1c (2026-05-11): integration tests for /management/info.
// The handler reads APP_PROFILE from std::env; tests use a module-local
// Mutex to serialize env mutations (same convention locked in Phase 1b).
// Gated to non-MongoDB because create_test_state currently requires the
// SQL pool path; mongo coverage lands in a later phase.
