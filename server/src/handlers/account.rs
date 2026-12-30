use axum::{
    extract::State,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Extension, Json, Router,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::dto::UserDto;
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::services::{AuthService, UserService};
use crate::AppState;

/// Account routes (current user)
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_account).post(save_account))
        .route("/change-password", post(change_password))
}

/// Public account routes (no authentication required)
pub fn public_routes() -> Router<AppState> {
    Router::new().route("/register", post(register))
}

/// Password length constraints (matching Spring Boot JHipster)
const PASSWORD_MIN_LENGTH: usize = 4;
const PASSWORD_MAX_LENGTH: usize = 100;

/// Check if password length is invalid
fn is_password_length_invalid(password: &str) -> bool {
    password.is_empty()
        || password.len() < PASSWORD_MIN_LENGTH
        || password.len() > PASSWORD_MAX_LENGTH
}

/// Registration request (matches Spring Boot ManagedUserVM)
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RegisterRequest {
    /// Username (login)
    pub login: String,
    /// Email address
    pub email: String,
    /// Password (4-100 characters)
    pub password: String,
    /// Language key
    #[serde(default)]
    pub lang_key: Option<String>,
}

/// Authentication routes
pub fn auth_routes() -> Router<AppState> {
    Router::new().route("/", post(authenticate))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    /// Username (login)
    pub username: String,
    /// Password
    pub password: String,
    /// Remember me flag for extended session
    #[serde(default)]
    pub remember_me: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    /// JWT authentication token
    pub id_token: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordRequest {
    /// Current password for verification
    pub current_password: String,
    /// New password to set
    pub new_password: String,
}

/// Request body for saving account settings (matches Angular Account model)
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SaveAccountRequest {
    /// First name
    pub first_name: Option<String>,
    /// Last name
    pub last_name: Option<String>,
    /// Email address
    pub email: String,
    /// Language key
    pub lang_key: Option<String>,
    /// Image URL
    pub image_url: Option<String>,
}

/// Authenticate user and return JWT token
/// Returns token in both Authorization header (for JHipster React) and response body
#[utoipa::path(
    post,
    path = "/api/authenticate",
    tag = "authentication",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Authentication successful", body = LoginResponse,
            headers(
                ("Authorization" = String, description = "Bearer token")
            )
        ),
        (status = 400, description = "Missing username or password"),
        (status = 401, description = "Invalid credentials")
    )
)]
pub async fn authenticate(
    State(state): State<AppState>,
    Json(login): Json<LoginRequest>,
) -> Result<Response, AppError> {
    // Validate required fields - return 400 for missing credentials (matching Spring Boot)
    if login.username.is_empty() {
        return Err(AppError::BadRequest("Username is required".to_string()));
    }
    if login.password.is_empty() {
        return Err(AppError::BadRequest("Password is required".to_string()));
    }

    let token = AuthService::authenticate(
        &state.db,
        &state.config,
        &login.username,
        &login.password,
        login.remember_me,
    )
    .await?;

    // Return token in both header and body for compatibility
    let response = (
        [(header::AUTHORIZATION, format!("Bearer {}", token))],
        Json(LoginResponse { id_token: token }),
    );

    Ok(response.into_response())
}

/// Get current user's account
#[utoipa::path(
    get,
    path = "/api/account",
    tag = "account",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Current user account info", body = UserDto),
        (status = 401, description = "Not authenticated")
    )
)]
pub async fn get_account(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Json<UserDto>, AppError> {
    // Check if user is authenticated (not anonymous)
    if auth_user.is_anonymous() {
        return Err(AppError::Unauthorized("Not authenticated".to_string()));
    }

    let user = UserService::find_by_login(&state.db, &auth_user.login)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", auth_user.login)))?;

    // Include authorities from JWT in the response
    let mut user_dto = UserDto::from(user);
    user_dto.authorities = Some(auth_user.authorities.clone());

    Ok(Json(user_dto))
}

/// POST /api/account - Save current user's account settings
///
/// Matches Spring Boot JHipster AccountResource.saveAccount():
/// - Updates first name, last name, email, lang key, and image URL
/// - Returns 200 OK on success
/// - Returns 400 Bad Request if email is already in use by another user
#[utoipa::path(
    post,
    path = "/api/account",
    tag = "account",
    security(("bearer_auth" = [])),
    request_body = SaveAccountRequest,
    responses(
        (status = 200, description = "Account saved successfully"),
        (status = 400, description = "Email already in use"),
        (status = 401, description = "Not authenticated")
    )
)]
pub async fn save_account(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(request): Json<SaveAccountRequest>,
) -> Result<StatusCode, AppError> {
    // Check if user is authenticated (not anonymous)
    if auth_user.is_anonymous() {
        return Err(AppError::Unauthorized("Not authenticated".to_string()));
    }

    // Check if email is already in use by another user
    if let Ok(Some(existing)) =
        UserService::find_by_email(&state.db, &request.email.to_lowercase()).await
    {
        if existing.login != auth_user.login {
            return Err(AppError::BadRequest("Email already in use".to_string()));
        }
    }

    // Update user account
    UserService::update_account(
        &state.db,
        &auth_user.login,
        request.first_name,
        request.last_name,
        request.email.to_lowercase(),
        request.lang_key,
        request.image_url,
    )
    .await?;

    Ok(StatusCode::OK)
}

/// Change current user's password
#[utoipa::path(
    post,
    path = "/api/account/change-password",
    tag = "account",
    security(("bearer_auth" = [])),
    request_body = ChangePasswordRequest,
    responses(
        (status = 200, description = "Password changed successfully"),
        (status = 400, description = "Invalid current password"),
        (status = 401, description = "Not authenticated")
    )
)]
pub async fn change_password(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(request): Json<ChangePasswordRequest>,
) -> Result<StatusCode, AppError> {
    AuthService::change_password(
        &state.db,
        &auth_user.login,
        &request.current_password,
        &request.new_password,
    )
    .await?;

    Ok(StatusCode::OK)
}

/// POST /api/register - Register a new user account
///
/// Matches Spring Boot JHipster AccountResource.registerAccount():
/// - Returns 201 Created on success
/// - Returns 400 Bad Request for invalid password or duplicate login/email
/// - When email is disabled, creates already-activated user
#[utoipa::path(
    post,
    path = "/api/register",
    tag = "account",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered successfully"),
        (status = 400, description = "Invalid password or duplicate login/email")
    )
)]
pub async fn register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Result<StatusCode, AppError> {
    // Validate password length (matching Spring Boot)
    if is_password_length_invalid(&request.password) {
        return Err(AppError::BadRequest(
            "Password must be between 4 and 100 characters".to_string(),
        ));
    }

    // Check login - error if already exists
    if let Ok(Some(_)) = UserService::find_by_login(&state.db, &request.login.to_lowercase()).await
    {
        return Err(AppError::BadRequest("Login already in use".to_string()));
    }

    // Check email - error if already exists
    if let Ok(Some(_)) = UserService::find_by_email(&state.db, &request.email.to_lowercase()).await
    {
        return Err(AppError::BadRequest("Email already in use".to_string()));
    }

    // Create user (already activated since email is disabled)
    let _user = UserService::create_registered_user(
        &state.db,
        request.login.to_lowercase(),
        request.email.to_lowercase(),
        &request.password,
        request.lang_key.clone(),
    )
    .await?;

    Ok(StatusCode::CREATED)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_login_request_deserialization() {
        let json = r#"{"username":"testuser","password":"password123","remember_me":true}"#;
        let request: LoginRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.username, "testuser");
        assert_eq!(request.password, "password123");
        assert!(request.remember_me);
    }

    #[test]
    fn test_login_request_default_remember_me() {
        let json = r#"{"username":"testuser","password":"password123"}"#;
        let request: LoginRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.username, "testuser");
        assert!(!request.remember_me);
    }

    #[test]
    fn test_login_response_serialization() {
        let response = LoginResponse {
            id_token: "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.test.signature".to_string(),
        };
        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("id_token"));
        assert!(json.contains("eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9"));
    }

    #[test]
    fn test_change_password_request_deserialization() {
        // Uses camelCase to match Angular client format
        let json = r#"{"currentPassword":"oldpass","newPassword":"newpass123"}"#;
        let request: ChangePasswordRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.current_password, "oldpass");
        assert_eq!(request.new_password, "newpass123");
    }

    #[test]
    fn test_login_request_debug() {
        let request = LoginRequest {
            username: "testuser".to_string(),
            password: "password123".to_string(),
            remember_me: false,
        };
        let debug_str = format!("{:?}", request);
        assert!(debug_str.contains("testuser"));
    }

    #[test]
    fn test_login_response_debug() {
        let response = LoginResponse {
            id_token: "test_token".to_string(),
        };
        let debug_str = format!("{:?}", response);
        assert!(debug_str.contains("test_token"));
    }

    #[test]
    fn test_change_password_request_debug() {
        let request = ChangePasswordRequest {
            current_password: "oldpass".to_string(),
            new_password: "newpass".to_string(),
        };
        let debug_str = format!("{:?}", request);
        assert!(debug_str.contains("oldpass"));
    }

    // Phase 2b (2026-05-11): is_password_length_invalid is the gatekeeper
    // for both `register` and `change_password`. Pin its boundary semantics
    // (4 <= len <= 100) so a future Spring-Boot-spec change can't drift the
    // contract without making someone explicitly update tests.
    #[test]
    fn test_is_password_length_invalid_rejects_empty() {
        assert!(is_password_length_invalid(""));
    }

    #[test]
    fn test_is_password_length_invalid_rejects_below_min() {
        // MIN is 4 — 3-char password must be rejected.
        assert!(is_password_length_invalid("abc"));
    }

    #[test]
    fn test_is_password_length_invalid_accepts_at_min() {
        // Exact MIN (4) is valid.
        assert!(!is_password_length_invalid("abcd"));
    }

    #[test]
    fn test_is_password_length_invalid_accepts_at_max() {
        // Exact MAX (100) is valid.
        let max = "x".repeat(100);
        assert!(!is_password_length_invalid(&max));
    }

    #[test]
    fn test_is_password_length_invalid_rejects_above_max() {
        // MAX + 1 must be rejected.
        let too_long = "x".repeat(101);
        assert!(is_password_length_invalid(&too_long));
    }
}
