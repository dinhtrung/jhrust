use axum::{
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::get,
    Extension, Json, Router,
};
use bson::oid::ObjectId;

use crate::dto::{CreateCurrencyDto, CurrencyDto, PageRequest, QsQuery, UpdateCurrencyDto};
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::models::RoleType;
use crate::services::CurrencyService;
use crate::AppState;

/// Currency routes
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_all).post(create))
        .route("/:id", get(get_one).put(update).delete(remove))
}

/// Get all currencies with pagination
#[utoipa::path(
    get,
    path = "/api/currencies",
    tag = "currencies",
    security(("bearer_auth" = [])),
    params(
        ("page" = Option<i64>, Query, description = "Page number (0-indexed)"),
        ("size" = Option<i64>, Query, description = "Page size"),
        ("sort" = Option<String>, Query, description = "Sort field and direction (e.g., 'id,asc')")
    ),
    responses(
        (status = 200, description = "List of currencies with pagination", body = Vec<CurrencyDto>,
            headers(
                ("X-Total-Count" = i64, description = "Total number of items")
            )
        ),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    )
)]
pub async fn get_all(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    QsQuery(page_request): QsQuery<PageRequest>,
) -> Result<impl IntoResponse, AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let (items, total) = CurrencyService::find_all(&state.db, &page_request).await?;

    let dtos: Vec<CurrencyDto> = items.into_iter().map(CurrencyDto::from).collect();

    let mut headers = HeaderMap::new();
    headers.insert(
        "X-Total-Count",
        HeaderValue::from_str(&total.to_string()).unwrap(),
    );

    Ok((headers, Json(dtos)))
}

/// Get currency by ID
#[utoipa::path(
    get,
    path = "/api/currencies/{id}",
    tag = "currencies",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "Currency ID")
    ),
    responses(
        (status = 200, description = "Currency found", body = CurrencyDto),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Currency not found")
    )
)]
pub async fn get_one(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<Json<CurrencyDto>, AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let object_id = ObjectId::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid ID format".to_string()))?;
    let item = CurrencyService::find_by_id(&state.db, object_id).await?;

    Ok(Json(CurrencyDto::from(item)))
}

/// Create a new currency
#[utoipa::path(
    post,
    path = "/api/currencies",
    tag = "currencies",
    security(("bearer_auth" = [])),
    request_body = CreateCurrencyDto,
    responses(
        (status = 201, description = "Currency created successfully", body = CurrencyDto),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    )
)]
pub async fn create(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(dto): Json<CreateCurrencyDto>,
) -> Result<(StatusCode, Json<CurrencyDto>), AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let item = CurrencyService::create(&state.db, dto, &auth_user.login).await?;

    Ok((StatusCode::CREATED, Json(CurrencyDto::from(item))))
}

/// Update an existing currency
#[utoipa::path(
    put,
    path = "/api/currencies/{id}",
    tag = "currencies",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "Currency ID")
    ),
    request_body = UpdateCurrencyDto,
    responses(
        (status = 200, description = "Currency updated successfully", body = CurrencyDto),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Currency not found")
    )
)]
pub async fn update(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<String>,
    Json(dto): Json<UpdateCurrencyDto>,
) -> Result<Json<CurrencyDto>, AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let object_id = ObjectId::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid ID format".to_string()))?;
    let item = CurrencyService::update(&state.db, object_id, dto, &auth_user.login).await?;

    Ok(Json(CurrencyDto::from(item)))
}

/// Delete a currency
#[utoipa::path(
    delete,
    path = "/api/currencies/{id}",
    tag = "currencies",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "Currency ID")
    ),
    responses(
        (status = 204, description = "Currency deleted successfully"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Currency not found")
    )
)]
pub async fn remove(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let object_id = ObjectId::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid ID format".to_string()))?;
    CurrencyService::delete(&state.db, object_id).await?;

    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    use crate::middleware::auth::auth_middleware;
    use crate::test_utils::{
        create_test_config, create_test_mongo_pool, create_test_user_mongo, generate_test_token,
    };
    use axum::http::StatusCode;
    use axum::middleware;
    use axum_test::TestServer;

    async fn create_test_app() -> (TestServer, crate::AppState) {
        let db = create_test_mongo_pool().await;
        let config = create_test_config();
        let state = crate::AppState { db, config };

        let app = Router::new()
            .nest("/api/currencies", routes())
            .layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            ))
            .with_state(state.clone());

        let server = TestServer::new(app).unwrap();
        (server, state)
    }

    fn get_auth_token(state: &crate::AppState) -> String {
        generate_test_token(&state.config, "user", &["ROLE_USER".to_string()])
    }

    #[tokio::test]
    async fn test_get_all_currencies() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let response = server
            .get("/api/currencies")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_get_all_currencies_unauthorized() {
        let (server, _state) = create_test_app().await;

        let response = server.get("/api/currencies").await;

        assert_eq!(response.status_code(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_create_currency() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let new_entity = serde_json::json!({
            "code": "test_value",
            "name": "test_value",
            "decimalPlaces": 1,
            "exchangeRate": 1.0,
            "active": true,
        });

        let response = server
            .post("/api/currencies")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&new_entity)
            .await;

        assert_eq!(response.status_code(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_get_currency_not_found() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let response = server
            .get("/api/currencies/507f1f77bcf86cd799439011")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(response.status_code(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_create_and_get_currency() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // Create a new entity
        let new_entity = serde_json::json!({
            "code": "test_create_get",
            "name": "test_create_get",
            "decimalPlaces": 42,
            "exchangeRate": 42.5,
            "active": true
        });

        let create_response = server
            .post("/api/currencies")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&new_entity)
            .await;

        assert_eq!(create_response.status_code(), StatusCode::CREATED);
        let created: serde_json::Value = create_response.json();
        let id = created["id"].as_str().unwrap();

        // Get the created entity
        let get_response = server
            .get(&format!("/api/currencies/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(get_response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_update_currency() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // First create an entity
        let new_entity = serde_json::json!({
            "code": "original_value",
            "name": "original_value",
            "decimalPlaces": 1,
            "exchangeRate": 1.0,
            "active": false
        });

        let create_response = server
            .post("/api/currencies")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&new_entity)
            .await;

        assert_eq!(create_response.status_code(), StatusCode::CREATED);
        let created: serde_json::Value = create_response.json();
        let id = created["id"].as_str().unwrap();

        // Update the entity
        let update_data = serde_json::json!({
            "code": "updated_value"
        });

        let update_response = server
            .put(&format!("/api/currencies/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&update_data)
            .await;

        assert_eq!(update_response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_delete_currency() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // First create an entity
        let new_entity = serde_json::json!({
            "code": "to_be_deleted",
            "name": "to_be_deleted",
            "decimalPlaces": 1,
            "exchangeRate": 1.0,
            "active": true
        });

        let create_response = server
            .post("/api/currencies")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&new_entity)
            .await;

        assert_eq!(create_response.status_code(), StatusCode::CREATED);
        let created: serde_json::Value = create_response.json();
        let id = created["id"].as_str().unwrap();

        // Delete the entity
        let delete_response = server
            .delete(&format!("/api/currencies/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(delete_response.status_code(), StatusCode::NO_CONTENT);

        // Verify it's deleted
        let get_response = server
            .get(&format!("/api/currencies/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(get_response.status_code(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_pagination_headers() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let response = server
            .get("/api/currencies")
            .add_query_param("page", "0")
            .add_query_param("size", "10")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(response.status_code(), StatusCode::OK);
        let headers = response.headers();
        assert!(headers.contains_key("x-total-count"));
    }
}
