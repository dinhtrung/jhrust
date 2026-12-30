use argon2::{Argon2, PasswordHash, PasswordVerifier};
use chrono::{Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};

use crate::config::AppConfig;
use crate::db::MongoPool;
use crate::errors::AppError;
use crate::services::UserService;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub auth: Vec<String>,
    pub exp: usize,
    pub iat: usize,
}

pub struct AuthService;

impl AuthService {
    /// Authenticate user and return JWT token
    pub async fn authenticate(
        db: &MongoPool,
        config: &AppConfig,
        username: &str,
        password: &str,
        remember_me: bool,
    ) -> Result<String, AppError> {
        // Find user by login
        let user = UserService::find_by_login(db, username)
            .await
            .map_err(|_| AppError::Unauthorized("Invalid username or password".to_string()))?;

        let user =
            user.ok_or_else(|| AppError::Unauthorized("Invalid username or password".to_string()))?;

        // Check if user is activated
        if !user.activated {
            return Err(AppError::Unauthorized("User is not activated".to_string()));
        }

        // Verify password
        let parsed_hash = PasswordHash::new(&user.password_hash)
            .map_err(|_| AppError::Internal("Invalid password hash".to_string()))?;

        Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .map_err(|_| AppError::Unauthorized("Invalid username or password".to_string()))?;

        // Get authorities directly from user (denormalized in MongoDB)
        let authorities = user.authorities.clone();

        // Generate JWT token
        let token = Self::generate_token(config, &user.login, &authorities, remember_me)?;

        Ok(token)
    }

    /// Generate JWT token
    pub fn generate_token(
        config: &AppConfig,
        login: &str,
        authorities: &[String],
        remember_me: bool,
    ) -> Result<String, AppError> {
        let now = Utc::now();
        let expiration = if remember_me {
            now + Duration::days(30)
        } else {
            now + Duration::hours(config.jwt_expiration_hours as i64)
        };

        let claims = Claims {
            sub: login.to_string(),
            auth: authorities.to_vec(),
            iat: now.timestamp() as usize,
            exp: expiration.timestamp() as usize,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(format!("Failed to generate token: {}", e)))
    }

    /// Change user password
    pub async fn change_password(
        db: &MongoPool,
        login: &str,
        current_password: &str,
        new_password: &str,
    ) -> Result<(), AppError> {
        // Find user
        let user = UserService::find_by_login(db, login).await?;
        let user = user.ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // Verify current password
        let parsed_hash = PasswordHash::new(&user.password_hash)
            .map_err(|_| AppError::Internal("Invalid password hash".to_string()))?;

        Argon2::default()
            .verify_password(current_password.as_bytes(), &parsed_hash)
            .map_err(|_| AppError::BadRequest("Current password is incorrect".to_string()))?;

        // Hash new password
        let new_hash = UserService::hash_password(new_password)?;

        // Update password
        UserService::update_password(db, login, &new_hash).await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;

    fn test_config() -> AppConfig {
        AppConfig {
            app_name: "test".to_string(),
            app_env: "test".to_string(),
            app_port: 8080,
            app_host: "127.0.0.1".to_string(),
            app_https: false,
            mongodb_uri: "mongodb://localhost:27017".to_string(),
            mongodb_database: "test".to_string(),
            jwt_secret: "test_secret_key_for_jwt_token_generation_12345".to_string(),
            jwt_expiration_hours: 24,
            static_files_dir: None,
            serve_static_files: false,
        }
    }

    #[test]
    fn test_generate_token_success() {
        let config = test_config();
        let result =
            AuthService::generate_token(&config, "testuser", &["ROLE_USER".to_string()], false);
        assert!(result.is_ok());
        let token = result.unwrap();
        assert!(!token.is_empty());
    }

    #[test]
    fn test_generate_token_with_remember_me() {
        let config = test_config();
        let result =
            AuthService::generate_token(&config, "testuser", &["ROLE_USER".to_string()], true);
        assert!(result.is_ok());
        let token = result.unwrap();
        assert!(!token.is_empty());
    }

    #[test]
    fn test_generate_token_with_multiple_authorities() {
        let config = test_config();
        let authorities = vec!["ROLE_USER".to_string(), "ROLE_ADMIN".to_string()];
        let result = AuthService::generate_token(&config, "admin", &authorities, false);
        assert!(result.is_ok());
    }

    #[test]
    fn test_claims_serialization() {
        let claims = Claims {
            sub: "testuser".to_string(),
            auth: vec!["ROLE_USER".to_string()],
            exp: 1234567890,
            iat: 1234567800,
        };
        let json = serde_json::to_string(&claims).unwrap();
        assert!(json.contains("\"sub\":\"testuser\""));
        assert!(json.contains("\"auth\":[\"ROLE_USER\"]"));
        assert!(json.contains("\"exp\":1234567890"));
        assert!(json.contains("\"iat\":1234567800"));
    }

    #[test]
    fn test_claims_deserialization() {
        let json = r#"{"sub":"testuser","auth":["ROLE_USER","ROLE_ADMIN"],"exp":1234567890,"iat":1234567800}"#;
        let claims: Claims = serde_json::from_str(json).unwrap();
        assert_eq!(claims.sub, "testuser");
        assert_eq!(claims.auth.len(), 2);
        assert_eq!(claims.exp, 1234567890);
        assert_eq!(claims.iat, 1234567800);
    }

    #[test]
    fn test_token_contains_valid_jwt_structure() {
        let config = test_config();
        let token = AuthService::generate_token(&config, "user", &["ROLE_USER".to_string()], false)
            .unwrap();
        // JWT tokens have 3 parts separated by dots
        let parts: Vec<&str> = token.split('.').collect();
        assert_eq!(parts.len(), 3, "JWT should have 3 parts");
    }

    #[test]
    fn test_claims_debug() {
        let claims = Claims {
            sub: "testuser".to_string(),
            auth: vec!["ROLE_USER".to_string()],
            exp: 1234567890,
            iat: 1234567800,
        };
        let debug_str = format!("{:?}", claims);
        assert!(debug_str.contains("testuser"));
        assert!(debug_str.contains("ROLE_USER"));
    }

    #[test]
    fn test_generate_token_empty_authorities() {
        let config = test_config();
        let result = AuthService::generate_token(&config, "testuser", &[], false);
        assert!(result.is_ok());
        let token = result.unwrap();
        assert!(!token.is_empty());
    }
}
