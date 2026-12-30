use axum::{
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::get,
    Extension, Json, Router,
};
use bson::oid::ObjectId;

use crate::dto::{BudgetDto, CreateBudgetDto, PageRequest, QsQuery, UpdateBudgetDto};
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::models::RoleType;
use crate::services::BudgetService;
use crate::AppState;

/// Budget routes
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_all).post(create))
        .route("/:id", get(get_one).put(update).delete(remove))
}

/// Get all budgets with pagination
#[utoipa::path(
    get,
    path = "/api/budgets",
    tag = "budgets",
    security(("bearer_auth" = [])),
    params(
        ("page" = Option<i64>, Query, description = "Page number (0-indexed)"),
        ("size" = Option<i64>, Query, description = "Page size"),
        ("sort" = Option<String>, Query, description = "Sort field and direction (e.g., 'id,asc')")
    ),
    responses(
        (status = 200, description = "List of budgets with pagination", body = Vec<BudgetDto>,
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

    let (items, total) = BudgetService::find_all(&state.db, &page_request).await?;

    let mut dtos: Vec<BudgetDto> = Vec::with_capacity(items.len());
    for item in items {
        let category = if let Some(ref id) = item.category_id {
            BudgetService::find_category_by_id(&state.db, *id).await?
        } else {
            None
        };
        let wallet = if let Some(ref id) = item.wallet_id {
            BudgetService::find_wallet_by_id(&state.db, *id).await?
        } else {
            None
        };
        let owner = if let Some(ref id) = item.owner_id {
            BudgetService::find_owner_by_id(&state.db, *id).await?
        } else {
            None
        };
        dtos.push(BudgetDto::from_with_relations(
            item, category, wallet, owner,
        ));
    }

    let mut headers = HeaderMap::new();
    headers.insert(
        "X-Total-Count",
        HeaderValue::from_str(&total.to_string()).unwrap(),
    );

    Ok((headers, Json(dtos)))
}

/// Get budget by ID
#[utoipa::path(
    get,
    path = "/api/budgets/{id}",
    tag = "budgets",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "Budget ID")
    ),
    responses(
        (status = 200, description = "Budget found", body = BudgetDto),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Budget not found")
    )
)]
pub async fn get_one(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<Json<BudgetDto>, AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let object_id = ObjectId::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid ID format".to_string()))?;
    let item = BudgetService::find_by_id(&state.db, object_id).await?;

    // Fetch related entities
    let category = if let Some(ref id) = item.category_id {
        BudgetService::find_category_by_id(&state.db, *id).await?
    } else {
        None
    };
    let wallet = if let Some(ref id) = item.wallet_id {
        BudgetService::find_wallet_by_id(&state.db, *id).await?
    } else {
        None
    };
    let owner = if let Some(ref id) = item.owner_id {
        BudgetService::find_owner_by_id(&state.db, *id).await?
    } else {
        None
    };

    Ok(Json(BudgetDto::from_with_relations(
        item, category, wallet, owner,
    )))
}

/// Create a new budget
#[utoipa::path(
    post,
    path = "/api/budgets",
    tag = "budgets",
    security(("bearer_auth" = [])),
    request_body = CreateBudgetDto,
    responses(
        (status = 201, description = "Budget created successfully", body = BudgetDto),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    )
)]
pub async fn create(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(dto): Json<CreateBudgetDto>,
) -> Result<(StatusCode, Json<BudgetDto>), AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let item = BudgetService::create(&state.db, dto, &auth_user.login).await?;

    // Fetch related entities for response
    let category = if let Some(ref id) = item.category_id {
        BudgetService::find_category_by_id(&state.db, *id).await?
    } else {
        None
    };
    let wallet = if let Some(ref id) = item.wallet_id {
        BudgetService::find_wallet_by_id(&state.db, *id).await?
    } else {
        None
    };
    let owner = if let Some(ref id) = item.owner_id {
        BudgetService::find_owner_by_id(&state.db, *id).await?
    } else {
        None
    };

    Ok((
        StatusCode::CREATED,
        Json(BudgetDto::from_with_relations(
            item, category, wallet, owner,
        )),
    ))
}

/// Update an existing budget
#[utoipa::path(
    put,
    path = "/api/budgets/{id}",
    tag = "budgets",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "Budget ID")
    ),
    request_body = UpdateBudgetDto,
    responses(
        (status = 200, description = "Budget updated successfully", body = BudgetDto),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Budget not found")
    )
)]
pub async fn update(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<String>,
    Json(dto): Json<UpdateBudgetDto>,
) -> Result<Json<BudgetDto>, AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let object_id = ObjectId::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid ID format".to_string()))?;
    let item = BudgetService::update(&state.db, object_id, dto, &auth_user.login).await?;

    // Fetch related entities for response
    let category = if let Some(ref id) = item.category_id {
        BudgetService::find_category_by_id(&state.db, *id).await?
    } else {
        None
    };
    let wallet = if let Some(ref id) = item.wallet_id {
        BudgetService::find_wallet_by_id(&state.db, *id).await?
    } else {
        None
    };
    let owner = if let Some(ref id) = item.owner_id {
        BudgetService::find_owner_by_id(&state.db, *id).await?
    } else {
        None
    };

    Ok(Json(BudgetDto::from_with_relations(
        item, category, wallet, owner,
    )))
}

/// Delete a budget
#[utoipa::path(
    delete,
    path = "/api/budgets/{id}",
    tag = "budgets",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "Budget ID")
    ),
    responses(
        (status = 204, description = "Budget deleted successfully"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Budget not found")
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
    BudgetService::delete(&state.db, object_id).await?;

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
            .nest("/api/budgets", routes())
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
    async fn test_get_all_budgets() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let response = server
            .get("/api/budgets")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_get_all_budgets_unauthorized() {
        let (server, _state) = create_test_app().await;

        let response = server.get("/api/budgets").await;

        assert_eq!(response.status_code(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_create_budget() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let new_entity = serde_json::json!({
            "name": "test_value",
            "amount": 1.0,
            "budgetPeriod": "test_value",
            "startDate": "2026-12-30",
            "notifyEnabled": true,
        });

        let response = server
            .post("/api/budgets")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&new_entity)
            .await;

        assert_eq!(response.status_code(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_get_budget_not_found() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let response = server
            .get("/api/budgets/507f1f77bcf86cd799439011")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(response.status_code(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_create_and_get_budget() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // Create a new entity
        let new_entity = serde_json::json!({
            "name": "test_create_get",
            "amount": 42.5,
            "budgetPeriod": "test_create_get",
            "startDate": "2026-09-22",
            "notifyEnabled": true
        });

        let create_response = server
            .post("/api/budgets")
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
            .get(&format!("/api/budgets/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(get_response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_update_budget() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // First create an entity
        let new_entity = serde_json::json!({
            "name": "original_value",
            "amount": 1.0,
            "budgetPeriod": "original_value",
            "startDate": "2026-12-25",
            "notifyEnabled": false
        });

        let create_response = server
            .post("/api/budgets")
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
            .put(&format!("/api/budgets/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&update_data)
            .await;

        assert_eq!(update_response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_delete_budget() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // First create an entity
        let new_entity = serde_json::json!({
            "name": "to_be_deleted",
            "amount": 1.0,
            "budgetPeriod": "to_be_deleted",
            "startDate": "2026-12-30",
            "notifyEnabled": true
        });

        let create_response = server
            .post("/api/budgets")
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
            .delete(&format!("/api/budgets/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(delete_response.status_code(), StatusCode::NO_CONTENT);

        // Verify it's deleted
        let get_response = server
            .get(&format!("/api/budgets/{}", id))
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
            .get("/api/budgets")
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
