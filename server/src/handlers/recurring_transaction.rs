use axum::{
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::get,
    Extension, Json, Router,
};
use bson::oid::ObjectId;

use crate::dto::{
    CreateRecurringTransactionDto, PageRequest, QsQuery, RecurringTransactionDto,
    UpdateRecurringTransactionDto,
};
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::models::RoleType;
use crate::services::RecurringTransactionService;
use crate::AppState;

/// RecurringTransaction routes
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_all).post(create))
        .route("/:id", get(get_one).put(update).delete(remove))
}

/// Get all recurringTransactions with pagination
#[utoipa::path(
    get,
    path = "/api/recurring-transactions",
    tag = "recurring-transactions",
    security(("bearer_auth" = [])),
    params(
        ("page" = Option<i64>, Query, description = "Page number (0-indexed)"),
        ("size" = Option<i64>, Query, description = "Page size"),
        ("sort" = Option<String>, Query, description = "Sort field and direction (e.g., 'id,asc')")
    ),
    responses(
        (status = 200, description = "List of recurringTransactions with pagination", body = Vec<RecurringTransactionDto>,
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

    let (items, total) = RecurringTransactionService::find_all(&state.db, &page_request).await?;

    let mut dtos: Vec<RecurringTransactionDto> = Vec::with_capacity(items.len());
    for item in items {
        let category = if let Some(ref id) = item.category_id {
            RecurringTransactionService::find_category_by_id(&state.db, *id).await?
        } else {
            None
        };
        let wallet = if let Some(ref id) = item.wallet_id {
            RecurringTransactionService::find_wallet_by_id(&state.db, *id).await?
        } else {
            None
        };
        let owner = if let Some(ref id) = item.owner_id {
            RecurringTransactionService::find_owner_by_id(&state.db, *id).await?
        } else {
            None
        };
        dtos.push(RecurringTransactionDto::from_with_relations(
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

/// Get recurringTransaction by ID
#[utoipa::path(
    get,
    path = "/api/recurring-transactions/{id}",
    tag = "recurring-transactions",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "RecurringTransaction ID")
    ),
    responses(
        (status = 200, description = "RecurringTransaction found", body = RecurringTransactionDto),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "RecurringTransaction not found")
    )
)]
pub async fn get_one(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<String>,
) -> Result<Json<RecurringTransactionDto>, AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let object_id = ObjectId::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid ID format".to_string()))?;
    let item = RecurringTransactionService::find_by_id(&state.db, object_id).await?;

    // Fetch related entities
    let category = if let Some(ref id) = item.category_id {
        RecurringTransactionService::find_category_by_id(&state.db, *id).await?
    } else {
        None
    };
    let wallet = if let Some(ref id) = item.wallet_id {
        RecurringTransactionService::find_wallet_by_id(&state.db, *id).await?
    } else {
        None
    };
    let owner = if let Some(ref id) = item.owner_id {
        RecurringTransactionService::find_owner_by_id(&state.db, *id).await?
    } else {
        None
    };

    Ok(Json(RecurringTransactionDto::from_with_relations(
        item, category, wallet, owner,
    )))
}

/// Create a new recurringTransaction
#[utoipa::path(
    post,
    path = "/api/recurring-transactions",
    tag = "recurring-transactions",
    security(("bearer_auth" = [])),
    request_body = CreateRecurringTransactionDto,
    responses(
        (status = 201, description = "RecurringTransaction created successfully", body = RecurringTransactionDto),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden")
    )
)]
pub async fn create(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Json(dto): Json<CreateRecurringTransactionDto>,
) -> Result<(StatusCode, Json<RecurringTransactionDto>), AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let item = RecurringTransactionService::create(&state.db, dto, &auth_user.login).await?;

    // Fetch related entities for response
    let category = if let Some(ref id) = item.category_id {
        RecurringTransactionService::find_category_by_id(&state.db, *id).await?
    } else {
        None
    };
    let wallet = if let Some(ref id) = item.wallet_id {
        RecurringTransactionService::find_wallet_by_id(&state.db, *id).await?
    } else {
        None
    };
    let owner = if let Some(ref id) = item.owner_id {
        RecurringTransactionService::find_owner_by_id(&state.db, *id).await?
    } else {
        None
    };

    Ok((
        StatusCode::CREATED,
        Json(RecurringTransactionDto::from_with_relations(
            item, category, wallet, owner,
        )),
    ))
}

/// Update an existing recurringTransaction
#[utoipa::path(
    put,
    path = "/api/recurring-transactions/{id}",
    tag = "recurring-transactions",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "RecurringTransaction ID")
    ),
    request_body = UpdateRecurringTransactionDto,
    responses(
        (status = 200, description = "RecurringTransaction updated successfully", body = RecurringTransactionDto),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "RecurringTransaction not found")
    )
)]
pub async fn update(
    State(state): State<AppState>,
    Extension(auth_user): Extension<AuthUser>,
    Path(id): Path<String>,
    Json(dto): Json<UpdateRecurringTransactionDto>,
) -> Result<Json<RecurringTransactionDto>, AppError> {
    if !auth_user.has_authority(RoleType::USER) {
        return Err(AppError::Forbidden("Access denied".to_string()));
    }

    let object_id = ObjectId::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid ID format".to_string()))?;
    let item =
        RecurringTransactionService::update(&state.db, object_id, dto, &auth_user.login).await?;

    // Fetch related entities for response
    let category = if let Some(ref id) = item.category_id {
        RecurringTransactionService::find_category_by_id(&state.db, *id).await?
    } else {
        None
    };
    let wallet = if let Some(ref id) = item.wallet_id {
        RecurringTransactionService::find_wallet_by_id(&state.db, *id).await?
    } else {
        None
    };
    let owner = if let Some(ref id) = item.owner_id {
        RecurringTransactionService::find_owner_by_id(&state.db, *id).await?
    } else {
        None
    };

    Ok(Json(RecurringTransactionDto::from_with_relations(
        item, category, wallet, owner,
    )))
}

/// Delete a recurringTransaction
#[utoipa::path(
    delete,
    path = "/api/recurring-transactions/{id}",
    tag = "recurring-transactions",
    security(("bearer_auth" = [])),
    params(
        ("id" = String, Path, description = "RecurringTransaction ID")
    ),
    responses(
        (status = 204, description = "RecurringTransaction deleted successfully"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "RecurringTransaction not found")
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
    RecurringTransactionService::delete(&state.db, object_id).await?;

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
            .nest("/api/recurring-transactions", routes())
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
    async fn test_get_all_recurring_transactions() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let response = server
            .get("/api/recurring-transactions")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_get_all_recurring_transactions_unauthorized() {
        let (server, _state) = create_test_app().await;

        let response = server.get("/api/recurring-transactions").await;

        assert_eq!(response.status_code(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_create_recurring_transaction() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let new_entity = serde_json::json!({
            "name": "test_value",
            "amount": 1.0,
            "frequency": "test_value",
            "intervalCount": 1,
            "nextRunDate": "2026-12-30",
            "active": true,
        });

        let response = server
            .post("/api/recurring-transactions")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&new_entity)
            .await;

        assert_eq!(response.status_code(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_get_recurring_transaction_not_found() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        let response = server
            .get("/api/recurring-transactions/507f1f77bcf86cd799439011")
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(response.status_code(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_create_and_get_recurring_transaction() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // Create a new entity
        let new_entity = serde_json::json!({
            "name": "test_create_get",
            "amount": 42.5,
            "frequency": "test_create_get",
            "intervalCount": 42,
            "nextRunDate": "2026-12-30",
            "active": true
        });

        let create_response = server
            .post("/api/recurring-transactions")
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
            .get(&format!("/api/recurring-transactions/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(get_response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_update_recurring_transaction() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // First create an entity
        let new_entity = serde_json::json!({
            "name": "original_value",
            "amount": 1.0,
            "frequency": "original_value",
            "intervalCount": 1,
            "nextRunDate": "2026-12-30",
            "active": false
        });

        let create_response = server
            .post("/api/recurring-transactions")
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
            .put(&format!("/api/recurring-transactions/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .json(&update_data)
            .await;

        assert_eq!(update_response.status_code(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_delete_recurring_transaction() {
        let (server, state) = create_test_app().await;
        create_test_user_mongo(&state.db).await;

        let token = get_auth_token(&state);

        // First create an entity
        let new_entity = serde_json::json!({
            "name": "to_be_deleted",
            "amount": 1.0,
            "frequency": "to_be_deleted",
            "intervalCount": 1,
            "nextRunDate": "2026-12-30",
            "active": true
        });

        let create_response = server
            .post("/api/recurring-transactions")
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
            .delete(&format!("/api/recurring-transactions/{}", id))
            .add_header(
                "Authorization".parse().unwrap(),
                format!("Bearer {}", token).parse().unwrap(),
            )
            .await;

        assert_eq!(delete_response.status_code(), StatusCode::NO_CONTENT);

        // Verify it's deleted
        let get_response = server
            .get(&format!("/api/recurring-transactions/{}", id))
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
            .get("/api/recurring-transactions")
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
