use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::models::Category;

/// Category DTO for API responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CategoryDto {
    pub id: String,
    pub name: String,
    pub category_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i32>,
    pub archived: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<String>,
}

impl From<Category> for CategoryDto {
    fn from(entity: Category) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
            category_type: entity.category_type,
            icon: entity.icon,
            color: entity.color,
            sort_order: entity.sort_order,
            archived: entity.archived,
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

/// DTO for creating a new Category
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCategoryDto {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub category_type: String,
    #[validate(length(max = 60))]
    pub icon: Option<String>,
    #[validate(length(max = 20))]
    pub color: Option<String>,
    pub sort_order: Option<i32>,
    pub archived: bool,
}

impl CreateCategoryDto {}

/// DTO for updating a Category
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCategoryDto {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 20))]
    pub category_type: Option<String>,
    #[validate(length(max = 60))]
    pub icon: Option<String>,
    #[validate(length(max = 20))]
    pub color: Option<String>,
    pub sort_order: Option<i32>,
    pub archived: Option<bool>,
}

impl UpdateCategoryDto {}

#[cfg(test)]
mod tests {
    use super::*;
    use bson::oid::ObjectId;
    use bson::DateTime as BsonDateTime;
    use validator::Validate;

    mod category_dto_tests {
        use super::*;

        fn create_test_entity() -> Category {
            Category {
                id: Some(ObjectId::new()),
                name: "test_value".to_string(),
                category_type: "test_value".to_string(),
                icon: Some("test_value".to_string()),
                color: Some("test_value".to_string()),
                sort_order: Some(42),
                archived: true,
                created_by: Some("system".to_string()),
                created_date: Some(BsonDateTime::now()),
                last_modified_by: Some("admin".to_string()),
                last_modified_date: Some(BsonDateTime::now()),
            }
        }

        #[test]
        fn test_category_dto_from_entity() {
            let entity = create_test_entity();
            let dto = CategoryDto::from(entity);
            assert!(!dto.id.is_empty());
            assert_eq!(dto.created_by, Some("system".to_string()));
            assert!(dto.created_date.is_some());
        }

        #[test]
        fn test_category_dto_serialization() {
            let entity = create_test_entity();
            let dto = CategoryDto::from(entity);
            let json = serde_json::to_string(&dto).unwrap();
            assert!(json.contains("\"id\":\""));
        }

        #[test]
        fn test_category_dto_deserialization() {
            let json = r#"{"id":"507f1f77bcf86cd799439011","name":"test","categoryType":"test","archived":true}"#;
            let dto: CategoryDto = serde_json::from_str(json).unwrap();
            assert_eq!(dto.id, "507f1f77bcf86cd799439011");
        }
    }

    mod create_category_dto_tests {
        use super::*;

        #[test]
        fn test_create_category_dto_valid() {
            let dto = CreateCategoryDto {
                name: "valid_value".to_string(),
                category_type: "valid_value".to_string(),
                icon: None,
                color: None,
                sort_order: None,
                archived: true,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_create_category_dto_deserialization() {
            let json = r#"{"name":"test_value","categoryType":"test_value","archived":true}"#;
            let result: Result<CreateCategoryDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }

        #[test]
        fn test_create_category_dto_empty_string_invalid() {
            let dto = CreateCategoryDto {
                name: "".to_string(),
                category_type: "valid".to_string(),
                icon: None,
                color: None,
                sort_order: None,
                archived: true,
            };
            assert!(dto.validate().is_err());
        }
    }

    mod update_category_dto_tests {
        use super::*;

        #[test]
        fn test_update_category_dto_all_none_valid() {
            let dto = UpdateCategoryDto {
                name: None,
                category_type: None,
                icon: None,
                color: None,
                sort_order: None,
                archived: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_update_category_dto_deserialization() {
            let json = r#"{}"#;
            let result: Result<UpdateCategoryDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }
    }
}
