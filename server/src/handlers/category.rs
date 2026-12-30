use axum::{
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::get,
    Extension, Json, Router,
};
use bson::oid::ObjectId;

use crate::dto::{CategoryDto, CreateCategoryDto, PageRequest, QsQuery, UpdateCategoryDto};
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::models::RoleType;
use crate::services::CategoryService;
use crate::AppState;

/// Category routes
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_all).post(create))
        .route("/:id", get(get_one).put(update).delete(remove))
}

/// Get all categories with pagination
#[utoipa::path(
    get,
    path = "/api/categories",
    tag = "categories",
    security(("bearer_auth" = [])),
    params(
        ("page" = Option<i64>, Query, description = "Page number (0-indexed)"),
        ("size" = Option<i64>, Query, description = "Page size"),
        ("sort" = Option<String>, Query, description = "Sort field and direction (e.g., 'id,asc')")
    ),
    responses(
        (status = 200, description = "List of categories with pagination", body = Vec<CategoryDto>,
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

    let (items, total) = CategoryService::find_all(&state.db, &page_request).await?;

    let dtos: Vec<CategoryDto> = items.into_iter().map(CategoryDto::from).collect();

    let mut headers = HeaderMap::new();
    headers.insert(
        "X-Total-Count",
        HeaderValue::from_str(&total.to_string()).unwrap(),
    );

    Ok((headers, Json(dtos)))
}

/// Get category by ID
#[utoipa::path(
    get,
    path = "/api/categories/{id}",
    tag = "categories",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "Category ID")
    ),
    responses(
        (status = 200, description = "Category found", body = CategoryDto),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Category not found")
    )
)]
pub async fn get_one(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<Json<CategoryDto>, AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let object_id = ObjectId::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid ID format".to_string()))?;
    let item = CategoryService::find_by_id(&state.db, object_id).await?;

    Ok(Json(CategoryDto::from(item)))
}

/// Create a new category
#[utoipa::path(
    post,
    path = "/api/categories",
    tag = "categories",
    security(("bearer_auth" = [])),
    request_body = CreateCategoryDto,
    responses(
        (status = 201, description = "Category created successfully", body = CategoryDto),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    )
)]
pub async fn create(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(dto): Json<CreateCategoryDto>,
) -> Result<(StatusCode, Json<CategoryDto>), AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let item = CategoryService::create(&state.db, dto, &auth_user.login).await?;

    Ok((StatusCode::CREATED, Json(CategoryDto::from(item))))
}

/// Update an existing category
#[utoipa::path(
    put,
    path = "/api/categories/{id}",
    tag = "categories",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "Category ID")
    ),
    request_body = UpdateCategoryDto,
    responses(
        (status = 200, description = "Category updated successfully", body = CategoryDto),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Category not found")
    )
)]
pub async fn update(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<String>,
    Json(dto): Json<UpdateCategoryDto>,
) -> Result<Json<CategoryDto>, AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let object_id = ObjectId::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid ID format".to_string()))?;
    let item = CategoryService::update(&state.db, object_id, dto, &auth_user.login).await?;

    Ok(Json(CategoryDto::from(item)))
}

/// Delete a category
#[utoipa::path(
    delete,
    path = "/api/categories/{id}",
    tag = "categories",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "Category ID")
    ),
    responses(
        (status = 204, description = "Category deleted successfully"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Category not found")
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
    CategoryService::delete(&state.db, object_id).await?;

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
            .nest("/api/categories", routes())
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
    async fn test_get_all_categories() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let response = server
            .get("/api/categories")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_get_all_categories_unauthorized() {
        let (server, _state) = create_test_app().await;

        let response = server.get("/api/categories").await;

        assert_eq!(response.status_code(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_create_category() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let new_entity = serde_json::json!({
            "name": "test_value",
            "categoryType": "test_value",
            "archived": true,
        });

        let response = server
            .post("/api/categories")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&new_entity)
            .await;

        assert_eq!(response.status_code(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_get_category_not_found() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let response = server
            .get("/api/categories/507f1f77bcf86cd799439011")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(response.status_code(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_create_and_get_category() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // Create a new entity
        let new_entity = serde_json::json!({
            "name": "test_create_get",
            "categoryType": "test_create_get",
            "archived": true
        });

        let create_response = server
            .post("/api/categories")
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
            .get(&format!("/api/categories/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(get_response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_update_category() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // First create an entity
        let new_entity = serde_json::json!({
            "name": "original_value",
            "categoryType": "original_value",
            "archived": false
        });

        let create_response = server
            .post("/api/categories")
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
            "name": "updated_value"
        });

        let update_response = server
            .put(&format!("/api/categories/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&update_data)
            .await;

        assert_eq!(update_response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_delete_category() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // First create an entity
        let new_entity = serde_json::json!({
            "name": "to_be_deleted",
            "categoryType": "to_be_deleted",
            "archived": true
        });

        let create_response = server
            .post("/api/categories")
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
            .delete(&format!("/api/categories/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(delete_response.status_code(), StatusCode::NO_CONTENT);

        // Verify it's deleted
        let get_response = server
            .get(&format!("/api/categories/{}", id))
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
            .get("/api/categories")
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
