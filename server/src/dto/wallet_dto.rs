use crate::dto::common::{
    deserialize_optional_object_id_relationship, deserialize_update_object_id_relationship,
};
use bson::oid::ObjectId;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::models::{User, Wallet};

/// Minimal DTO for User relationship in Wallet responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WalletUserRelationDto {
    pub id: String,
}

impl From<User> for WalletUserRelationDto {
    fn from(entity: User) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
        }
    }
}

/// Wallet DTO for API responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WalletDto {
    pub id: String,
    pub name: String,
    pub wallet_type: String,
    pub currency_code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_balance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_balance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_limit: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_day: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_due_day: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub exclude_from_report: bool,
    pub archived: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<WalletUserRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<String>,
}

impl From<Wallet> for WalletDto {
    fn from(entity: Wallet) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
            wallet_type: entity.wallet_type,
            currency_code: entity.currency_code,
            initial_balance: entity.initial_balance,
            current_balance: entity.current_balance,
            credit_limit: entity.credit_limit,
            statement_day: entity.statement_day,
            payment_due_day: entity.payment_due_day,
            icon: entity.icon,
            color: entity.color,
            exclude_from_report: entity.exclude_from_report,
            archived: entity.archived,
            owner: None,
            created_by: entity.created_by,
            created_date: entity
                .created_date
                .and_then(|d| d.try_to_rfc3339_string().ok()),
            last_modified_by: entity.last_modified_by,
            last_modified_date: entity
                .last_modified_date
                .and_then(|d| d.try_to_rfc3339_string().ok()),
        }
    }
}

impl WalletDto {
    /// Create a DTO from entity with related entities
    pub fn from_with_relations(entity: Wallet, owner: Option<User>) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
            wallet_type: entity.wallet_type,
            currency_code: entity.currency_code,
            initial_balance: entity.initial_balance,
            current_balance: entity.current_balance,
            credit_limit: entity.credit_limit,
            statement_day: entity.statement_day,
            payment_due_day: entity.payment_due_day,
            icon: entity.icon,
            color: entity.color,
            exclude_from_report: entity.exclude_from_report,
            archived: entity.archived,
            owner: owner.map(WalletUserRelationDto::from),
            created_by: entity.created_by,
            created_date: entity
                .created_date
                .and_then(|d| d.try_to_rfc3339_string().ok()),
            last_modified_by: entity.last_modified_by,
            last_modified_date: entity
                .last_modified_date
                .and_then(|d| d.try_to_rfc3339_string().ok()),
        }
    }
}

/// DTO for creating a new Wallet
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateWalletDto {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub wallet_type: String,
    #[validate(length(min = 3, max = 3))]
    pub currency_code: String,
    #[validate(range(min = 0.0))]
    pub initial_balance: Option<f64>,
    pub current_balance: Option<f64>,
    #[validate(range(min = 0.0))]
    pub credit_limit: Option<f64>,
    #[validate(range(min = 1, max = 31))]
    pub statement_day: Option<i32>,
    #[validate(range(min = 1, max = 31))]
    pub payment_due_day: Option<i32>,
    #[validate(length(max = 60))]
    pub icon: Option<String>,
    #[validate(length(max = 20))]
    pub color: Option<String>,
    pub exclude_from_report: bool,
    pub archived: bool,
    #[serde(
        default,
        rename = "owner",
        deserialize_with = "deserialize_optional_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub owner_id: Option<ObjectId>,
}

impl CreateWalletDto {}

/// DTO for updating a Wallet
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateWalletDto {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 20))]
    pub wallet_type: Option<String>,
    #[validate(length(min = 3, max = 3))]
    pub currency_code: Option<String>,
    #[validate(range(min = 0.0))]
    pub initial_balance: Option<f64>,
    pub current_balance: Option<f64>,
    #[validate(range(min = 0.0))]
    pub credit_limit: Option<f64>,
    #[validate(range(min = 1, max = 31))]
    pub statement_day: Option<i32>,
    #[validate(range(min = 1, max = 31))]
    pub payment_due_day: Option<i32>,
    #[validate(length(max = 60))]
    pub icon: Option<String>,
    #[validate(length(max = 20))]
    pub color: Option<String>,
    pub exclude_from_report: Option<bool>,
    pub archived: Option<bool>,
    #[serde(
        default,
        rename = "owner",
        deserialize_with = "deserialize_update_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub owner_id: Option<Option<ObjectId>>,
}

impl UpdateWalletDto {}

#[cfg(test)]
mod tests {
    use super::*;
    use bson::oid::ObjectId;
    use bson::DateTime as BsonDateTime;
    use validator::Validate;

    mod wallet_dto_tests {
        use super::*;

        fn create_test_entity() -> Wallet {
            Wallet {
                id: Some(ObjectId::new()),
                name: "test_value".to_string(),
                wallet_type: "test_value".to_string(),
                currency_code: "test_value".to_string(),
                initial_balance: Some(42.5),
                current_balance: Some(42.5),
                credit_limit: Some(42.5),
                statement_day: Some(42),
                payment_due_day: Some(42),
                icon: Some("test_value".to_string()),
                color: Some("test_value".to_string()),
                exclude_from_report: true,
                archived: true,
                owner_id: Some(ObjectId::new()),
                created_by: Some("system".to_string()),
                created_date: Some(BsonDateTime::now()),
                last_modified_by: Some("admin".to_string()),
                last_modified_date: Some(BsonDateTime::now()),
            }
        }

        #[test]
        fn test_wallet_dto_from_entity() {
            let entity = create_test_entity();
            let dto = WalletDto::from(entity);
            assert!(!dto.id.is_empty());
            assert_eq!(dto.created_by, Some("system".to_string()));
            assert!(dto.created_date.is_some());
        }

        #[test]
        fn test_wallet_dto_serialization() {
            let entity = create_test_entity();
            let dto = WalletDto::from(entity);
            let json = serde_json::to_string(&dto).unwrap();
            assert!(json.contains("\"id\":\""));
        }

        #[test]
        fn test_wallet_dto_deserialization() {
            let json = r#"{"id":"507f1f77bcf86cd799439011","name":"test","walletType":"test","currencyCode":"test","excludeFromReport":true,"archived":true}"#;
            let dto: WalletDto = serde_json::from_str(json).unwrap();
            assert_eq!(dto.id, "507f1f77bcf86cd799439011");
        }
    }

    mod create_wallet_dto_tests {
        use super::*;

        #[test]
        fn test_create_wallet_dto_valid() {
            let dto = CreateWalletDto {
                name: "valid_value".to_string(),
                wallet_type: "valid_value".to_string(),
                currency_code: "VND".to_string(),
                initial_balance: None,
                current_balance: None,
                credit_limit: None,
                statement_day: None,
                payment_due_day: None,
                icon: None,
                color: None,
                exclude_from_report: true,
                archived: true,
                owner_id: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_create_wallet_dto_deserialization() {
            let json = r#"{"name":"test_value","walletType":"test_value","currencyCode":"test_value","excludeFromReport":true,"archived":true}"#;
            let result: Result<CreateWalletDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }

        #[test]
        fn test_create_wallet_dto_empty_string_invalid() {
            let dto = CreateWalletDto {
                name: "".to_string(),
                wallet_type: "valid".to_string(),
                currency_code: "valid".to_string(),
                initial_balance: None,
                current_balance: None,
                credit_limit: None,
                statement_day: None,
                payment_due_day: None,
                icon: None,
                color: None,
                exclude_from_report: true,
                archived: true,
                owner_id: None,
            };
            assert!(dto.validate().is_err());
        }
    }

    mod update_wallet_dto_tests {
        use super::*;

        #[test]
        fn test_update_wallet_dto_all_none_valid() {
            let dto = UpdateWalletDto {
                name: None,
                wallet_type: None,
                currency_code: None,
                initial_balance: None,
                current_balance: None,
                credit_limit: None,
                statement_day: None,
                payment_due_day: None,
                icon: None,
                color: None,
                exclude_from_report: None,
                archived: None,
                owner_id: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_update_wallet_dto_deserialization() {
            let json = r#"{}"#;
            let result: Result<UpdateWalletDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }
    }
}
