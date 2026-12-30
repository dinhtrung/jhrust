use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Extension, Json, Router,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::dto::{CreateUserDto, PageRequest, QsQuery, UpdateUserDto, UserDto};
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::models::RoleType;
use crate::models::{NewUser, UpdateUser};
use crate::services::UserService;
use crate::AppState;

/// Public user routes (limited info)
pub fn routes() -> Router<AppState> {
    Router::new().route("/", get(get_public_users))
}

/// Admin user management routes
pub fn admin_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(get_all_users)
                .post(create_user)
                .put(update_user_from_body),
        )
        .route("/:login", get(get_user).delete(delete_user))
}

/// Authority routes (full CRUD; admin only). Bug #14 fix from 1-a.5.0:
/// prior version was GET-only with a hard-coded ROLE_ADMIN/ROLE_USER vec,
/// so the cypress entity/authority.cy.ts test (POST /api/authorities) got
/// 405 Method Not Allowed.
pub fn authority_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_authorities).post(create_authority))
        .route("/:name", get(get_authority).delete(delete_authority))
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct AuthorityDto {
    /// Authority name (e.g., ROLE_ADMIN, ROLE_USER)
    #[validate(length(min = 1, max = 50))]
    pub name: String,
}

/// Get all authorities (admin only)
#[utoipa::path(
    get,
    path = "/api/authorities",
    tag = "user-management",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of all authorities", body = Vec<AuthorityDto>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required")
    )
)]
pub async fn get_authorities(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Json<Vec<AuthorityDto>>, AppError> {
    if !auth_user.has_authority(RoleType::ADMIN) {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }

    let names = UserService::find_all_authorities(&state.db).await?;
    Ok(Json(
        names
            .into_iter()
            .map(|name| AuthorityDto { name })
            .collect(),
    ))
}

/// Get a single authority by name (admin only). Bug #14 follow-on:
/// the Angular entity-detail view fetches /:name and a 404 made the
/// front-end's error handler null-deref on `.message`.
#[utoipa::path(
    get,
    path = "/api/authorities/{name}",
    tag = "user-management",
    security(("bearer_auth" = [])),
    params(
        ("name" = String, Path, description = "Authority name")
    ),
    responses(
        (status = 200, description = "Authority found", body = AuthorityDto),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "Authority not found")
    )
)]
pub async fn get_authority(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(name): Path<String>,
) -> Result<Json<AuthorityDto>, AppError> {
    if !auth_user.has_authority(RoleType::ADMIN) {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }
    let names = UserService::find_all_authorities(&state.db).await?;
    names
        .into_iter()
        .find(|n| n == &name)
        .map(|name| Json(AuthorityDto { name }))
        .ok_or_else(|| AppError::NotFound(format!("Authority '{}' not found", name)))
}

/// Create a new authority (admin only)
#[utoipa::path(
    post,
    path = "/api/authorities",
    tag = "user-management",
    security(("bearer_auth" = [])),
    request_body = AuthorityDto,
    responses(
        (status = 201, description = "Authority created", body = AuthorityDto),
        (status = 400, description = "Invalid name or already exists"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required")
    )
)]
pub async fn create_authority(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(dto): Json<AuthorityDto>,
) -> Result<(StatusCode, Json<AuthorityDto>), AppError> {
    if !auth_user.has_authority(RoleType::ADMIN) {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }
    dto.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    UserService::create_authority(&state.db, &dto.name).await?;
    Ok((StatusCode::CREATED, Json(dto)))
}

/// Delete an authority (admin only)
#[utoipa::path(
    delete,
    path = "/api/authorities/{name}",
    tag = "user-management",
    security(("bearer_auth" = [])),
    params(
        ("name" = String, Path, description = "Authority name")
    ),
    responses(
        (status = 204, description = "Authority deleted"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "Authority not found")
    )
)]
pub async fn delete_authority(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(name): Path<String>,
) -> Result<StatusCode, AppError> {
    if !auth_user.has_authority(RoleType::ADMIN) {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }
    UserService::delete_authority(&state.db, &name).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get public user list (limited info, for non-admin users)
async fn get_public_users(
    State(state): State<AppState>,
    QsQuery(page_request): QsQuery<PageRequest>,
) -> Result<Response, AppError> {
    let (users, total) = UserService::find_all(&state.db, &page_request).await?;

    let user_dtos: Vec<UserDto> = users.into_iter().map(UserDto::from).collect();

    let response = (
        [(
            header::HeaderName::from_static("x-total-count"),
            total.to_string(),
        )],
        Json(user_dtos),
    );

    Ok(response.into_response())
}

/// Get all users with pagination (admin only)
#[utoipa::path(
    get,
    path = "/api/admin/users",
    tag = "user-management",
    security(("bearer_auth" = [])),
    params(
        ("page" = Option<i64>, Query, description = "Page number (0-indexed)"),
        ("size" = Option<i64>, Query, description = "Page size"),
        ("sort" = Option<String>, Query, description = "Sort field and direction (e.g., 'id,asc')")
    ),
    responses(
        (status = 200, description = "List of users with pagination", body = Vec<UserDto>,
            headers(
                ("x-total-count" = i64, description = "Total number of users")
            )
        ),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required")
    )
)]
pub async fn get_all_users(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    QsQuery(page_request): QsQuery<PageRequest>,
) -> Result<Response, AppError> {
    if !auth_user.has_authority(RoleType::ADMIN) {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }

    let (users, total) = UserService::find_all(&state.db, &page_request).await?;

    let mut user_dtos: Vec<UserDto> = Vec::new();
    for user in users {
        let mut dto = UserDto::from(user.clone());
        if let Ok(authorities) = UserService::get_authorities(&state.db, user.id.unwrap()).await {
            dto.authorities = Some(authorities);
        }
        user_dtos.push(dto);
    }

    let response = (
        [(
            header::HeaderName::from_static("x-total-count"),
            total.to_string(),
        )],
        Json(user_dtos),
    );

    Ok(response.into_response())
}

/// Get user by login (admin only)
#[utoipa::path(
    get,
    path = "/api/admin/users/{login}",
    tag = "user-management",
    security(("bearer_auth" = [])),
    params(
        ("login" = String, Path, description = "User login")
    ),
    responses(
        (status = 200, description = "User found", body = UserDto),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "User not found")
    )
)]
pub async fn get_user(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(login): Path<String>,
) -> Result<Json<UserDto>, AppError> {
    if !auth_user.has_authority(RoleType::ADMIN) {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }

    let user = UserService::find_by_login(&state.db, &login)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", login)))?;
    let mut user_dto = UserDto::from(user.clone());

    // Load authorities
    if let Some(id) = user.id {
        if let Ok(authorities) = UserService::get_authorities(&state.db, id).await {
            user_dto.authorities = Some(authorities);
        }
    }

    Ok(Json(user_dto))
}

/// Create a new user (admin only)
#[utoipa::path(
    post,
    path = "/api/admin/users",
    tag = "user-management",
    security(("bearer_auth" = [])),
    request_body = CreateUserDto,
    responses(
        (status = 201, description = "User created successfully", body = UserDto),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required")
    )
)]
pub async fn create_user(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(create_dto): Json<CreateUserDto>,
) -> Result<(StatusCode, Json<UserDto>), AppError> {
    if !auth_user.has_authority(RoleType::ADMIN) {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }

    // Admin-create-user with optional password (bug #13, see CreateUserDto).
    let password = create_dto
        .password
        .clone()
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let password_hash = UserService::hash_password(&password)?;
    let now = bson::DateTime::now();

    let new_user = NewUser {
        login: create_dto.login,
        password_hash,
        first_name: create_dto.first_name,
        last_name: create_dto.last_name,
        email: create_dto.email,
        activated: create_dto.activated.unwrap_or(true),
        lang_key: create_dto.lang_key,
        image_url: create_dto.image_url,
        authorities: create_dto
            .authorities
            .unwrap_or_else(|| vec!["ROLE_USER".to_string()]),
        created_by: Some(auth_user.login.clone()),
        created_date: Some(now),
        last_modified_by: Some(auth_user.login.clone()),
        last_modified_date: Some(now),
    };

    let user = UserService::create(&state.db, new_user).await?;

    Ok((StatusCode::CREATED, Json(UserDto::from(user))))
}

/// Update an existing user (admin only) - uses login from request body
/// This endpoint is used by JHipster Angular UI which sends the full user object
#[utoipa::path(
    put,
    path = "/api/admin/users",
    tag = "user-management",
    security(("bearer_auth" = [])),
    request_body = UpdateUserDto,
    responses(
        (status = 200, description = "User updated successfully", body = UserDto),
        (status = 400, description = "Invalid input or missing login"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "User not found")
    )
)]
pub async fn update_user_from_body(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(update_dto): Json<UpdateUserDto>,
) -> Result<Json<UserDto>, AppError> {
    if !auth_user.has_authority(RoleType::ADMIN) {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }

    // Extract login from the body
    let login = update_dto
        .login
        .clone()
        .ok_or_else(|| AppError::BadRequest("Login is required".to_string()))?;

    let user = UserService::find_by_login(&state.db, &login)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", login)))?;

    let now = bson::DateTime::now();
    let update = UpdateUser {
        first_name: update_dto.first_name,
        last_name: update_dto.last_name,
        email: update_dto.email,
        activated: update_dto.activated,
        lang_key: update_dto.lang_key,
        image_url: update_dto.image_url,
        authorities: update_dto.authorities,
        last_modified_by: Some(auth_user.login.clone()),
        last_modified_date: Some(now),
    };

    let updated_user =
        UserService::update(&state.db, user.id.unwrap(), update, &auth_user.login).await?;

    Ok(Json(UserDto::from(updated_user)))
}

/// Delete a user (admin only)
#[utoipa::path(
    delete,
    path = "/api/admin/users/{login}",
    tag = "user-management",
    security(("bearer_auth" = [])),
    params(
        ("login" = String, Path, description = "User login")
    ),
    responses(
        (status = 204, description = "User deleted successfully"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "User not found")
    )
)]
pub async fn delete_user(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(login): Path<String>,
) -> Result<StatusCode, AppError> {
    if !auth_user.has_authority(RoleType::ADMIN) {
        return Err(AppError::Forbidden("Admin access required".to_string()));
    }

    let user = UserService::find_by_login(&state.db, &login)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", login)))?;
    UserService::delete(&state.db, user.id.unwrap()).await?;

    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_authority_dto_serialization() {
        let dto = AuthorityDto {
            name: "ROLE_ADMIN".to_string(),
        };
        let json = serde_json::to_string(&dto).unwrap();
        assert!(json.contains("ROLE_ADMIN"));
    }
}
