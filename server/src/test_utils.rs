//! Test utilities for integration testing
//!
//! Provides helpers for setting up test MongoDB database and test fixtures.

use bson::{doc, DateTime as BsonDateTime};
use mongodb::{options::ClientOptions, Client, Database};
use std::sync::Arc;

use crate::config::AppConfig;
use crate::db::MongoPool;
use crate::models::User;
use crate::services::UserService;
use crate::AppState;
// separate each test on its own db
use std::sync::atomic::{AtomicU64};
use std::sync::atomic::Ordering;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Creates a test MongoDB pool connected to a test database
///
/// Uses the TEST_MONGODB_URI environment variable if set,
/// otherwise falls back to MONGODB_URI,
/// or uses a default local MongoDB connection.
pub async fn create_test_mongo_pool() -> MongoPool {
    let mongodb_uri = std::env::var("TEST_MONGODB_URI")
        .or_else(|_| std::env::var("MONGODB_URI"))
        .unwrap_or_else(|_| "mongodb://localhost:27017".to_string());

    let base_name = std::env::var("TEST_MONGODB_DATABASE")
        .or_else(|_| std::env::var("MONGODB_DATABASE").map(|s| format!("{}_test", s)))
        .unwrap_or_else(|_| "jhrust_test".to_string());
    let database_name = format!("{}_{}_{}", base_name, std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed));

    let mut client_options = ClientOptions::parse(&mongodb_uri)
        .await
        .expect("Failed to parse MongoDB URI");
    client_options.app_name = Some("jhrust_test".to_string());

    let client = Client::with_options(client_options).expect("Failed to create MongoDB client");

    let database = client.database(&database_name);

    // Clean up existing test data for isolation
    clean_test_data_mongo(&database).await;

    Arc::new(database)
}

/// Cleans up test data for isolation between tests
async fn clean_test_data_mongo(db: &Database) {
    // Drop all collections except authorities
    let collections: Vec<String> = db.list_collection_names().await.unwrap_or_default();
    for collection_name in collections {
        if collection_name != "authorities" {
            let _ = db
                .collection::<bson::Document>(&collection_name)
                .drop()
                .await;
        }
    }

    // Recreate authorities
    let authorities = db.collection::<bson::Document>("authorities");
    let _ = authorities.delete_many(doc! {}).await;
    let _ = authorities
        .insert_many(vec![
            doc! { "_id": "ROLE_ADMIN" },
            doc! { "_id": "ROLE_USER" },
        ])
        .await;
}

/// Creates a test configuration for MongoDB
pub fn create_test_config() -> AppConfig {
    AppConfig {
        app_name: "test_app".to_string(),
        app_env: "test".to_string(),
        app_port: 8080,
        app_host: "127.0.0.1".to_string(),
        app_https: false,
        mongodb_uri: std::env::var("TEST_MONGODB_URI")
            .or_else(|_| std::env::var("MONGODB_URI"))
            .unwrap_or_else(|_| "mongodb://localhost:27017".to_string()),
        mongodb_database: std::env::var("TEST_MONGODB_DATABASE")
            .or_else(|_| std::env::var("MONGODB_DATABASE").map(|s| format!("{}_test", s)))
            .unwrap_or_else(|_| "jhrust_test".to_string()),
        jwt_secret: "test_jwt_secret_key_for_testing_purposes_only_12345".to_string(),
        jwt_expiration_hours: 24,
        static_files_dir: None,
        serve_static_files: false,
    }
}

/// Creates a test AppState with test database (async version for MongoDB)
pub async fn create_test_state() -> AppState {
    AppState {
        db: create_test_mongo_pool().await,
        config: create_test_config(),
    }
}

/// Creates a test admin user in MongoDB and returns their login
pub async fn create_test_admin_mongo(db: &MongoPool) -> String {
    // Check if admin already exists
    if let Ok(Some(_user)) = UserService::find_by_login(db, "admin").await {
        return "admin".to_string();
    }

    // Create new admin user
    let password_hash = UserService::hash_password("admin123").expect("Failed to hash password");
    let now = BsonDateTime::now();

    let user = User {
        id: None,
        login: "admin".to_string(),
        password_hash,
        first_name: Some("Admin".to_string()),
        last_name: Some("User".to_string()),
        email: "admin@localhost".to_string(),
        activated: true,
        lang_key: Some("en".to_string()),
        image_url: None,
        authorities: vec!["ROLE_ADMIN".to_string(), "ROLE_USER".to_string()],
        created_by: Some("system".to_string()),
        created_date: Some(now),
        last_modified_by: Some("system".to_string()),
        last_modified_date: Some(now),
    };

    let collection = db.collection::<User>("users");
    collection
        .insert_one(&user)
        .await
        .expect("Failed to create admin user");

    "admin".to_string()
}

/// Creates a test regular user in MongoDB and returns their login
pub async fn create_test_user_mongo(db: &MongoPool) -> String {
    // Check if user already exists
    if let Ok(Some(_user)) = UserService::find_by_login(db, "user").await {
        return "user".to_string();
    }

    // Create new user
    let password_hash = UserService::hash_password("user123").expect("Failed to hash password");
    let now = BsonDateTime::now();

    let user = User {
        id: None,
        login: "user".to_string(),
        password_hash,
        first_name: Some("Test".to_string()),
        last_name: Some("User".to_string()),
        email: "user@localhost".to_string(),
        activated: true,
        lang_key: Some("en".to_string()),
        image_url: None,
        authorities: vec!["ROLE_USER".to_string()],
        created_by: Some("system".to_string()),
        created_date: Some(now),
        last_modified_by: Some("system".to_string()),
        last_modified_date: Some(now),
    };

    let collection = db.collection::<User>("users");
    collection
        .insert_one(&user)
        .await
        .expect("Failed to create test user");

    "user".to_string()
}

/// Generates a valid JWT token for testing
pub fn generate_test_token(config: &AppConfig, login: &str, authorities: &[String]) -> String {
    crate::services::AuthService::generate_token(config, login, authorities, false)
        .expect("Failed to generate test token")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_test_mongo_pool() {
        let db = create_test_mongo_pool().await;
        // Verify we can list collections
        let collections = db.list_collection_names().await;
        assert!(collections.is_ok());
    }

    #[test]
    fn test_create_test_config() {
        let config = create_test_config();
        assert_eq!(config.app_env, "test");
        assert!(!config.jwt_secret.is_empty());
    }

    #[tokio::test]
    async fn test_create_test_admin_mongo() {
        let db = create_test_mongo_pool().await;
        let login = create_test_admin_mongo(&db).await;
        assert_eq!(login, "admin");

        // Verify user exists
        let user = UserService::find_by_login(&db, "admin")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(user.email, "admin@localhost");
        assert!(user.activated);
    }

    #[tokio::test]
    async fn test_create_test_user_mongo() {
        let db = create_test_mongo_pool().await;
        let login = create_test_user_mongo(&db).await;
        assert_eq!(login, "user");

        // Verify user exists
        let user = UserService::find_by_login(&db, "user")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(user.email, "user@localhost");
    }

    #[test]
    fn test_generate_test_token() {
        let config = create_test_config();
        let token = generate_test_token(&config, "testuser", &["ROLE_USER".to_string()]);
        assert!(!token.is_empty());
        // JWT tokens have 3 parts
        assert_eq!(token.split('.').count(), 3);
    }
}
