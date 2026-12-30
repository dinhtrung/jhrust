use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::models::Event;

/// Event DTO for API responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EventDto {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<String>,
}

impl From<Event> for EventDto {
    fn from(entity: Event) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: entity.name,
            start_date: entity.start_date,
            end_date: entity.end_date,
            note: entity.note,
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

/// DTO for creating a new Event
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateEventDto {
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    pub start_date: Option<chrono::NaiveDate>,
    pub end_date: Option<chrono::NaiveDate>,
    pub note: Option<String>,
}

impl CreateEventDto {}

/// DTO for updating a Event
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEventDto {
    #[validate(length(min = 1, max = 120))]
    pub name: Option<String>,
    pub start_date: Option<chrono::NaiveDate>,
    pub end_date: Option<chrono::NaiveDate>,
    pub note: Option<String>,
}

impl UpdateEventDto {}

#[cfg(test)]
mod tests {
    use super::*;
    use bson::oid::ObjectId;
    use bson::DateTime as BsonDateTime;
    use validator::Validate;

    mod event_dto_tests {
        use chrono::NaiveDate;

        use super::*;

        fn create_test_entity() -> Event {
            Event {
                id: Some(ObjectId::new()),
                name: "test_value".to_string(),
                start_date: NaiveDate::from_ymd_opt(2026, 12, 30),
                end_date: NaiveDate::from_ymd_opt(2026, 12, 30),
                note: Some("test_value".to_string()),
                created_by: Some("system".to_string()),
                created_date: Some(BsonDateTime::now()),
                last_modified_by: Some("admin".to_string()),
                last_modified_date: Some(BsonDateTime::now()),
            }
        }

        #[test]
        fn test_event_dto_from_entity() {
            let entity = create_test_entity();
            let dto = EventDto::from(entity);
            assert!(!dto.id.is_empty());
            assert_eq!(dto.created_by, Some("system".to_string()));
            assert!(dto.created_date.is_some());
        }

        #[test]
        fn test_event_dto_serialization() {
            let entity = create_test_entity();
            let dto = EventDto::from(entity);
            let json = serde_json::to_string(&dto).unwrap();
            assert!(json.contains("\"id\":\""));
        }

        #[test]
        fn test_event_dto_deserialization() {
            let json = r#"{"id":"507f1f77bcf86cd799439011","name":"test"}"#;
            let dto: EventDto = serde_json::from_str(json).unwrap();
            assert_eq!(dto.id, "507f1f77bcf86cd799439011");
        }
    }

    mod create_event_dto_tests {
        use super::*;

        #[test]
        fn test_create_event_dto_valid() {
            let dto = CreateEventDto {
                name: "valid_value".to_string(),
                start_date: None,
                end_date: None,
                note: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_create_event_dto_deserialization() {
            let json = r#"{"name":"test_value"}"#;
            let result: Result<CreateEventDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }

        #[test]
        fn test_create_event_dto_empty_string_invalid() {
            let dto = CreateEventDto {
                name: "".to_string(),
                start_date: None,
                end_date: None,
                note: None,
            };
            assert!(dto.validate().is_err());
        }
    }

    mod update_event_dto_tests {
        use super::*;

        #[test]
        fn test_update_event_dto_all_none_valid() {
            let dto = UpdateEventDto {
                name: None,
                start_date: None,
                end_date: None,
                note: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_update_event_dto_deserialization() {
            let json = r#"{}"#;
            let result: Result<UpdateEventDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }
    }
}
