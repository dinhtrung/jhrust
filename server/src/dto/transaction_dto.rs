use crate::dto::common::{deserialize_bson_datetime, deserialize_option_bson_datetime};
use crate::dto::common::{
    deserialize_optional_object_id_relationship, deserialize_update_object_id_relationship,
};
use bson::oid::ObjectId;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::models::{Category, Event, Transaction, User, Wallet};

/// Minimal DTO for Category relationship in Transaction responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransactionCategoryRelationDto {
    pub id: String,
    pub name: String,
}

impl From<Category> for TransactionCategoryRelationDto {
    fn from(entity: Category) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
        }
    }
}

/// Minimal DTO for Wallet relationship in Transaction responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransactionWalletRelationDto {
    pub id: String,
    pub name: String,
}

impl From<Wallet> for TransactionWalletRelationDto {
    fn from(entity: Wallet) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
        }
    }
}

/// Minimal DTO for Event relationship in Transaction responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransactionEventRelationDto {
    pub id: String,
    pub name: String,
}

impl From<Event> for TransactionEventRelationDto {
    fn from(entity: Event) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
        }
    }
}

/// Minimal DTO for User relationship in Transaction responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransactionUserRelationDto {
    pub id: String,
}

impl From<User> for TransactionUserRelationDto {
    fn from(entity: User) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
        }
    }
}

/// Transaction DTO for API responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransactionDto {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub amount: f64,
    pub transaction_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
    pub exclude_report: bool,
    pub transaction_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_group_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<TransactionCategoryRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<TransactionWalletRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<TransactionEventRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<TransactionUserRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<String>,
}

impl From<Transaction> for TransactionDto {
    fn from(entity: Transaction) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            note: entity.note,
            amount: entity.amount,
            transaction_date: entity
                .transaction_date
                .try_to_rfc3339_string()
                .unwrap_or_default(),
            currency_code: entity.currency_code,
            exclude_report: entity.exclude_report,
            transaction_type: entity.transaction_type,
            transfer_group_id: entity.transfer_group_id,
            category: None,
            wallet: None,
            event: None,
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

impl TransactionDto {
    /// Create a DTO from entity with related entities
    pub fn from_with_relations(
        entity: Transaction,
        category: Option<Category>,
        wallet: Option<Wallet>,
        event: Option<Event>,
        owner: Option<User>,
    ) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            note: entity.note,
            amount: entity.amount,
            transaction_date: entity
                .transaction_date
                .try_to_rfc3339_string()
                .unwrap_or_default(),
            currency_code: entity.currency_code,
            exclude_report: entity.exclude_report,
            transaction_type: entity.transaction_type,
            transfer_group_id: entity.transfer_group_id,
            category: category.map(TransactionCategoryRelationDto::from),
            wallet: wallet.map(TransactionWalletRelationDto::from),
            event: event.map(TransactionEventRelationDto::from),
            owner: owner.map(TransactionUserRelationDto::from),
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

/// DTO for creating a new Transaction
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateTransactionDto {
    pub note: Option<String>,
    pub amount: f64,
    #[serde(deserialize_with = "deserialize_bson_datetime")]
    pub transaction_date: bson::DateTime,
    #[validate(length(min = 3, max = 3))]
    pub currency_code: Option<String>,
    pub exclude_report: bool,
    #[validate(length(min = 1, max = 20))]
    pub transaction_type: String,
    #[validate(length(max = 36))]
    pub transfer_group_id: Option<String>,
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
        rename = "event",
        deserialize_with = "deserialize_optional_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub event_id: Option<ObjectId>,
    #[serde(
        default,
        rename = "owner",
        deserialize_with = "deserialize_optional_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub owner_id: Option<ObjectId>,
}

impl CreateTransactionDto {}

/// DTO for updating a Transaction
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTransactionDto {
    pub note: Option<String>,
    pub amount: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_option_bson_datetime")]
    pub transaction_date: Option<bson::DateTime>,
    #[validate(length(min = 3, max = 3))]
    pub currency_code: Option<String>,
    pub exclude_report: Option<bool>,
    #[validate(length(max = 20))]
    pub transaction_type: Option<String>,
    #[validate(length(max = 36))]
    pub transfer_group_id: Option<String>,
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
        rename = "event",
        deserialize_with = "deserialize_update_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub event_id: Option<Option<ObjectId>>,
    #[serde(
        default,
        rename = "owner",
        deserialize_with = "deserialize_update_object_id_relationship"
    )]
    #[schema(value_type = Option<String>)]
    pub owner_id: Option<Option<ObjectId>>,
}

impl UpdateTransactionDto {}

#[cfg(test)]
mod tests {
    use super::*;
    use bson::oid::ObjectId;
    use bson::DateTime as BsonDateTime;
    use validator::Validate;

    mod transaction_dto_tests {
        use super::*;

        fn create_test_entity() -> Transaction {
            Transaction {
                id: Some(ObjectId::new()),
                note: Some("test_value".to_string()),
                amount: 42.5,
                transaction_date: BsonDateTime::now(),
                currency_code: Some("test_value".to_string()),
                exclude_report: true,
                transaction_type: "test_value".to_string(),
                transfer_group_id: Some("test_value".to_string()),
                category_id: Some(ObjectId::new()),
                wallet_id: Some(ObjectId::new()),
                event_id: Some(ObjectId::new()),
                owner_id: Some(ObjectId::new()),
                created_by: Some("system".to_string()),
                created_date: Some(BsonDateTime::now()),
                last_modified_by: Some("admin".to_string()),
                last_modified_date: Some(BsonDateTime::now()),
            }
        }

        #[test]
        fn test_transaction_dto_from_entity() {
            let entity = create_test_entity();
            let dto = TransactionDto::from(entity);
            assert!(!dto.id.is_empty());
            assert_eq!(dto.created_by, Some("system".to_string()));
            assert!(dto.created_date.is_some());
        }

        #[test]
        fn test_transaction_dto_serialization() {
            let entity = create_test_entity();
            let dto = TransactionDto::from(entity);
            let json = serde_json::to_string(&dto).unwrap();
            assert!(json.contains("\"id\":\""));
        }

        #[test]
        fn test_transaction_dto_deserialization() {
            let json = r#"{"id":"507f1f77bcf86cd799439011","amount":1.0,"transactionDate":"2024-01-01T00:00:00Z","excludeReport":true,"transactionType":"test"}"#;
            let dto: TransactionDto = serde_json::from_str(json).unwrap();
            assert_eq!(dto.id, "507f1f77bcf86cd799439011");
        }
    }

    mod create_transaction_dto_tests {
        use super::*;

        #[test]
        fn test_create_transaction_dto_valid() {
            let dto = CreateTransactionDto {
                note: None,
                amount: 1.0,
                transaction_date: BsonDateTime::now(),
                currency_code: None,
                exclude_report: true,
                transaction_type: "valid_value".to_string(),
                transfer_group_id: None,
                category_id: None,
                wallet_id: None,
                event_id: None,
                owner_id: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_create_transaction_dto_deserialization() {
            let json = r#"{"amount":1.0,"transactionDate":"2024-01-01T00:00:00Z","excludeReport":true,"transactionType":"test_value"}"#;
            let result: Result<CreateTransactionDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }

        #[test]
        fn test_create_transaction_dto_empty_string_invalid() {
            let dto = CreateTransactionDto {
                note: None,
                amount: 1.0,
                transaction_date: BsonDateTime::now(),
                currency_code: None,
                exclude_report: true,
                transaction_type: "".to_string(),
                transfer_group_id: None,
                category_id: None,
                wallet_id: None,
                event_id: None,
                owner_id: None,
            };
            assert!(dto.validate().is_err());
        }
    }

    mod update_transaction_dto_tests {
        use super::*;

        #[test]
        fn test_update_transaction_dto_all_none_valid() {
            let dto = UpdateTransactionDto {
                note: None,
                amount: None,
                transaction_date: None,
                currency_code: None,
                exclude_report: None,
                transaction_type: None,
                transfer_group_id: None,
                category_id: None,
                wallet_id: None,
                event_id: None,
                owner_id: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_update_transaction_dto_deserialization() {
            let json = r#"{}"#;
            let result: Result<UpdateTransactionDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }
    }
}
