use crate::dto::common::{
    deserialize_optional_object_id_relationship, deserialize_update_object_id_relationship,
};
use bson::oid::ObjectId;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::models::{Category, RecurringTransaction, User, Wallet};

/// Minimal DTO for Category relationship in RecurringTransaction responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecurringTransactionCategoryRelationDto {
    pub id: String,
    pub name: String,
}

impl From<Category> for RecurringTransactionCategoryRelationDto {
    fn from(entity: Category) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
        }
    }
}

/// Minimal DTO for Wallet relationship in RecurringTransaction responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecurringTransactionWalletRelationDto {
    pub id: String,
    pub name: String,
}

impl From<Wallet> for RecurringTransactionWalletRelationDto {
    fn from(entity: Wallet) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
        }
    }
}

/// Minimal DTO for User relationship in RecurringTransaction responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecurringTransactionUserRelationDto {
    pub id: String,
}

impl From<User> for RecurringTransactionUserRelationDto {
    fn from(entity: User) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
        }
    }
}

/// RecurringTransaction DTO for API responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecurringTransactionDto {
    pub id: String,
    pub name: String,
    pub amount: f64,
    pub frequency: String,
    pub interval_count: i32,
    pub next_run_date: chrono::NaiveDate,
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<RecurringTransactionCategoryRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<RecurringTransactionWalletRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<RecurringTransactionUserRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<String>,
}

impl From<RecurringTransaction> for RecurringTransactionDto {
    fn from(entity: RecurringTransaction) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
            amount: entity.amount,
            frequency: entity.frequency,
            interval_count: entity.interval_count,
            next_run_date: entity.next_run_date,
            active: entity.active,
            note: entity.note,
            category: None,
            wallet: None,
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

impl RecurringTransactionDto {
    /// Create a DTO from entity with related entities
    pub fn from_with_relations(
        entity: RecurringTransaction,
        category: Option<Category>,
        wallet: Option<Wallet>,
        owner: Option<User>,
    ) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
            amount: entity.amount,
            frequency: entity.frequency,
            interval_count: entity.interval_count,
            next_run_date: entity.next_run_date,
            active: entity.active,
            note: entity.note,
            category: category.map(RecurringTransactionCategoryRelationDto::from),
            wallet: wallet.map(RecurringTransactionWalletRelationDto::from),
            owner: owner.map(RecurringTransactionUserRelationDto::from),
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

/// DTO for creating a new RecurringTransaction
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateRecurringTransactionDto {
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    pub amount: f64,
    #[validate(length(min = 1, max = 20))]
    pub frequency: String,
    #[validate(range(min = 1))]
    pub interval_count: i32,
    pub next_run_date: chrono::NaiveDate,
    pub active: bool,
    pub note: Option<String>,
    #[serde(
        default,
        rename = "category",
        deserialize_with = "deserialize_optional_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub category_id: Option<ObjectId>,
    #[serde(
        default,
        rename = "wallet",
        deserialize_with = "deserialize_optional_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub wallet_id: Option<ObjectId>,
    #[serde(
        default,
        rename = "owner",
        deserialize_with = "deserialize_optional_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub owner_id: Option<ObjectId>,
}

impl CreateRecurringTransactionDto {}

/// DTO for updating a RecurringTransaction
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRecurringTransactionDto {
    #[validate(length(max = 120))]
    pub name: Option<String>,
    pub amount: Option<f64>,
    #[validate(length(max = 20))]
    pub frequency: Option<String>,
    #[validate(range(min = 1))]
    pub interval_count: Option<i32>,
    pub next_run_date: Option<chrono::NaiveDate>,
    pub active: Option<bool>,
    pub note: Option<String>,
    #[serde(
        default,
        rename = "category",
        deserialize_with = "deserialize_update_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub category_id: Option<Option<ObjectId>>,
    #[serde(
        default,
        rename = "wallet",
        deserialize_with = "deserialize_update_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub wallet_id: Option<Option<ObjectId>>,
    #[serde(
        default,
        rename = "owner",
        deserialize_with = "deserialize_update_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub owner_id: Option<Option<ObjectId>>,
}

impl UpdateRecurringTransactionDto {}

#[cfg(test)]
mod tests {
    use super::*;
    use bson::oid::ObjectId;
    use bson::DateTime as BsonDateTime;
    use validator::Validate;

    mod recurring_transaction_dto_tests {
        use chrono::NaiveDate;

        use super::*;

        fn create_test_entity() -> RecurringTransaction {
            RecurringTransaction {
                id: Some(ObjectId::new()),
                name: "test_value".to_string(),
                amount: 42.5,
                frequency: "test_value".to_string(),
                interval_count: 42,
                next_run_date: NaiveDate::from_ymd_opt(2026, 12, 30).unwrap(),
                active: true,
                note: Some("test_value".to_string()),
                category_id: Some(ObjectId::new()),
                wallet_id: Some(ObjectId::new()),
                owner_id: Some(ObjectId::new()),
                created_by: Some("system".to_string()),
                created_date: Some(BsonDateTime::now()),
                last_modified_by: Some("admin".to_string()),
                last_modified_date: Some(BsonDateTime::now()),
            }
        }

        #[test]
        fn test_recurring_transaction_dto_from_entity() {
            let entity = create_test_entity();
            let dto = RecurringTransactionDto::from(entity);
            assert!(!dto.id.is_empty());
            assert_eq!(dto.created_by, Some("system".to_string()));
            assert!(dto.created_date.is_some());
        }

        #[test]
        fn test_recurring_transaction_dto_serialization() {
            let entity = create_test_entity();
            let dto = RecurringTransactionDto::from(entity);
            let json = serde_json::to_string(&dto).unwrap();
            assert!(json.contains("\"id\":\""));
        }

        #[test]
        fn test_recurring_transaction_dto_deserialization() {
            let json = r#"{"id":"507f1f77bcf86cd799439011","name":"test","amount":1.0,"frequency":"test","intervalCount":1,"nextRunDate":"2026-12-30","active":true}"#;
            let dto: RecurringTransactionDto = serde_json::from_str(json).unwrap();
            assert_eq!(dto.id, "507f1f77bcf86cd799439011");
        }
    }

    mod create_recurring_transaction_dto_tests {
        use chrono::NaiveDate;

        use super::*;

        #[test]
        fn test_create_recurring_transaction_dto_valid() {
            let dto = CreateRecurringTransactionDto {
                name: "valid_value".to_string(),
                amount: 1.0,
                frequency: "valid_value".to_string(),
                interval_count: 1,
                next_run_date: NaiveDate::from_ymd_opt(2026, 12, 30).unwrap(),
                active: true,
                note: None,
                category_id: None,
                wallet_id: None,
                owner_id: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_create_recurring_transaction_dto_deserialization() {
            let json = r#"{"name":"test_value","amount":1.0,"frequency":"test_value","intervalCount":1,"nextRunDate":"2026-12-30","active":true}"#;
            let result: Result<CreateRecurringTransactionDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }

        #[test]
        fn test_create_recurring_transaction_dto_empty_string_invalid() {
            let dto = CreateRecurringTransactionDto {
                name: "".to_string(),
                amount: 1.0,
                frequency: "valid".to_string(),
                interval_count: 1,
                next_run_date: NaiveDate::from_ymd_opt(2026, 12, 30).unwrap(),
                active: true,
                note: None,
                category_id: None,
                wallet_id: None,
                owner_id: None,
            };
            assert!(dto.validate().is_err());
        }
    }

    mod update_recurring_transaction_dto_tests {
        use super::*;

        #[test]
        fn test_update_recurring_transaction_dto_all_none_valid() {
            let dto = UpdateRecurringTransactionDto {
                name: None,
                amount: None,
                frequency: None,
                interval_count: None,
                next_run_date: None,
                active: None,
                note: None,
                category_id: None,
                wallet_id: None,
                owner_id: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_update_recurring_transaction_dto_deserialization() {
            let json = r#"{}"#;
            let result: Result<UpdateRecurringTransactionDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }
    }
}
