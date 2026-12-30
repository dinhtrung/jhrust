use crate::dto::common::{
    deserialize_optional_object_id_relationship, deserialize_update_object_id_relationship,
};
use bson::oid::ObjectId;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::models::{Budget, Category, User, Wallet};

/// Minimal DTO for Category relationship in Budget responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BudgetCategoryRelationDto {
    pub id: String,
    pub name: String,
}

impl From<Category> for BudgetCategoryRelationDto {
    fn from(entity: Category) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
        }
    }
}

/// Minimal DTO for Wallet relationship in Budget responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BudgetWalletRelationDto {
    pub id: String,
    pub name: String,
}

impl From<Wallet> for BudgetWalletRelationDto {
    fn from(entity: Wallet) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
        }
    }
}

/// Minimal DTO for User relationship in Budget responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BudgetUserRelationDto {
    pub id: String,
}

impl From<User> for BudgetUserRelationDto {
    fn from(entity: User) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
        }
    }
}

/// Budget DTO for API responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BudgetDto {
    pub id: String,
    pub name: String,
    pub amount: f64,
    pub budget_period: String,
    pub start_date: chrono::NaiveDate,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_threshold_percent: Option<i32>,
    pub notify_enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<BudgetCategoryRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<BudgetWalletRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<BudgetUserRelationDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<String>,
}

impl From<Budget> for BudgetDto {
    fn from(entity: Budget) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
            amount: entity.amount,
            budget_period: entity.budget_period,
            start_date: entity.start_date,
            end_date: entity.end_date,
            alert_threshold_percent: entity.alert_threshold_percent,
            notify_enabled: entity.notify_enabled,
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

impl BudgetDto {
    /// Create a DTO from entity with related entities
    pub fn from_with_relations(
        entity: Budget,
        category: Option<Category>,
        wallet: Option<Wallet>,
        owner: Option<User>,
    ) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
            amount: entity.amount,
            budget_period: entity.budget_period,
            start_date: entity.start_date,
            end_date: entity.end_date,
            alert_threshold_percent: entity.alert_threshold_percent,
            notify_enabled: entity.notify_enabled,
            category: category.map(BudgetCategoryRelationDto::from),
            wallet: wallet.map(BudgetWalletRelationDto::from),
            owner: owner.map(BudgetUserRelationDto::from),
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

/// DTO for creating a new Budget
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateBudgetDto {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(range(min = 0.0))]
    pub amount: f64,
    #[validate(length(min = 1, max = 20))]
    pub budget_period: String,
    pub start_date: chrono::NaiveDate,
    pub end_date: Option<chrono::NaiveDate>,
    #[validate(range(min = 0, max = 100))]
    pub alert_threshold_percent: Option<i32>,
    pub notify_enabled: bool,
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

impl CreateBudgetDto {}

/// DTO for updating a Budget
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBudgetDto {
    #[validate(length(max = 100))]
    pub name: Option<String>,
    #[validate(range(min = 0.0))]
    pub amount: Option<f64>,
    #[validate(length(max = 20))]
    pub budget_period: Option<String>,
    pub start_date: Option<chrono::NaiveDate>,
    pub end_date: Option<chrono::NaiveDate>,
    #[validate(range(min = 0, max = 100))]
    pub alert_threshold_percent: Option<i32>,
    pub notify_enabled: Option<bool>,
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

impl UpdateBudgetDto {}

#[cfg(test)]
mod tests {
    use super::*;
    use bson::oid::ObjectId;
    use bson::DateTime as BsonDateTime;
    use validator::Validate;

    mod budget_dto_tests {
        use chrono::NaiveDate;

        use super::*;

        fn create_test_entity() -> Budget {
            Budget {
                id: Some(ObjectId::new()),
                name: "test_value".to_string(),
                amount: 42.5,
                budget_period: "test_value".to_string(),
                start_date: NaiveDate::from_ymd_opt(2026, 12, 30).unwrap(),
                end_date: NaiveDate::from_ymd_opt(2026, 12, 30),
                alert_threshold_percent: Some(42),
                notify_enabled: true,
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
        fn test_budget_dto_from_entity() {
            let entity = create_test_entity();
            let dto = BudgetDto::from(entity);
            assert!(!dto.id.is_empty());
            assert_eq!(dto.created_by, Some("system".to_string()));
            assert!(dto.created_date.is_some());
        }

        #[test]
        fn test_budget_dto_serialization() {
            let entity = create_test_entity();
            let dto = BudgetDto::from(entity);
            let json = serde_json::to_string(&dto).unwrap();
            assert!(json.contains("\"id\":\""));
        }

        #[test]
        fn test_budget_dto_deserialization() {
            let json = r#"{"id":"507f1f77bcf86cd799439011","name":"test","amount":1.0,"budgetPeriod":"test","startDate":"1990-06-15","notifyEnabled":true}"#;
            let dto: BudgetDto = serde_json::from_str(json).unwrap();
            assert_eq!(dto.id, "507f1f77bcf86cd799439011");
        }
    }

    mod create_budget_dto_tests {
        use chrono::NaiveDate;

        use super::*;

        #[test]
        fn test_create_budget_dto_valid() {
            let dto = CreateBudgetDto {
                name: "valid_value".to_string(),
                amount: 1.0,
                budget_period: "valid_value".to_string(),
                start_date: NaiveDate::from_ymd_opt(2026, 12, 30).unwrap(),
                end_date: None,
                alert_threshold_percent: None,
                notify_enabled: true,
                category_id: None,
                wallet_id: None,
                owner_id: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_create_budget_dto_deserialization() {
            let json = r#"{"name":"test_value","amount":1.0,"budgetPeriod":"test_value","startDate":"1990-06-15","notifyEnabled":true}"#;
            let result: Result<CreateBudgetDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }

        #[test]
        fn test_create_budget_dto_empty_string_invalid() {
            let dto = CreateBudgetDto {
                name: "".to_string(),
                amount: 1.0,
                budget_period: "valid".to_string(),
                start_date: NaiveDate::from_ymd_opt(2026, 12, 30).unwrap(),
                end_date: None,
                alert_threshold_percent: None,
                notify_enabled: true,
                category_id: None,
                wallet_id: None,
                owner_id: None,
            };
            assert!(dto.validate().is_err());
        }
    }

    mod update_budget_dto_tests {
        use super::*;

        #[test]
        fn test_update_budget_dto_all_none_valid() {
            let dto = UpdateBudgetDto {
                name: None,
                amount: None,
                budget_period: None,
                start_date: None,
                end_date: None,
                alert_threshold_percent: None,
                notify_enabled: None,
                category_id: None,
                wallet_id: None,
                owner_id: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_update_budget_dto_deserialization() {
            let json = r#"{}"#;
            let result: Result<UpdateBudgetDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }
    }
}
