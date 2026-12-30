use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::models::Currency;

/// Currency DTO for API responses
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyDto {
    pub id: String,
    pub code: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    pub decimal_places: i32,
    pub exchange_rate: f64,
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<String>,
}

impl From<Currency> for CurrencyDto {
    fn from(entity: Currency) -> Self {
        Self {
            id: entity.id.map(|id| id.to_hex()).unwrap_or_default(),
            code: entity.code,
            name: entity.name,
            symbol: entity.symbol,
            decimal_places: entity.decimal_places,
            exchange_rate: entity.exchange_rate,
            active: entity.active,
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

/// DTO for creating a new Currency
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCurrencyDto {
    #[validate(length(min = 3, max = 3))]
    pub code: String,
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(max = 10))]
    pub symbol: Option<String>,
    #[validate(range(min = 0, max = 4))]
    pub decimal_places: i32,
    #[validate(range(min = 0.0))]
    pub exchange_rate: f64,
    pub active: bool,
}

impl CreateCurrencyDto {}

/// DTO for updating a Currency
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCurrencyDto {
    #[validate(length(min = 3, max = 3))]
    pub code: Option<String>,
    #[validate(length(max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 10))]
    pub symbol: Option<String>,
    #[validate(range(min = 0, max = 4))]
    pub decimal_places: Option<i32>,
    #[validate(range(min = 0.0))]
    pub exchange_rate: Option<f64>,
    pub active: Option<bool>,
}

impl UpdateCurrencyDto {}

#[cfg(test)]
mod tests {
    use super::*;
    use bson::oid::ObjectId;
    use bson::DateTime as BsonDateTime;
    use validator::Validate;

    mod currency_dto_tests {
        use super::*;

        fn create_test_entity() -> Currency {
            Currency {
                id: Some(ObjectId::new()),
                code: "VND".to_string(),
                name: "Vietnam Dong".to_string(),
                symbol: Some("d".to_string()),
                decimal_places: 42,
                exchange_rate: 42.5,
                active: true,
                created_by: Some("system".to_string()),
                created_date: Some(BsonDateTime::now()),
                last_modified_by: Some("admin".to_string()),
                last_modified_date: Some(BsonDateTime::now()),
            }
        }

        #[test]
        fn test_currency_dto_from_entity() {
            let entity = create_test_entity();
            let dto = CurrencyDto::from(entity);
            assert!(!dto.id.is_empty());
            assert_eq!(dto.created_by, Some("system".to_string()));
            assert!(dto.created_date.is_some());
        }

        #[test]
        fn test_currency_dto_serialization() {
            let entity = create_test_entity();
            let dto = CurrencyDto::from(entity);
            let json = serde_json::to_string(&dto).unwrap();
            assert!(json.contains("\"id\":\""));
        }

        #[test]
        fn test_currency_dto_deserialization() {
            let json = r#"{"id":"507f1f77bcf86cd799439011","code":"test","name":"test","decimalPlaces":1,"exchangeRate":1.0,"active":true}"#;
            let dto: CurrencyDto = serde_json::from_str(json).unwrap();
            assert_eq!(dto.id, "507f1f77bcf86cd799439011");
        }
    }

    mod create_currency_dto_tests {
        use super::*;

        #[test]
        fn test_create_currency_dto_valid() {
            let dto = CreateCurrencyDto {
                code: "USD".to_string(),
                name: "US Dollar".to_string(),
                symbol: None,
                decimal_places: 1,
                exchange_rate: 1.0,
                active: true,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_create_currency_dto_deserialization() {
            let json = r#"{"code":"test_value","name":"test_value","decimalPlaces":1,"exchangeRate":1.0,"active":true}"#;
            let result: Result<CreateCurrencyDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }

        #[test]
        fn test_create_currency_dto_empty_string_invalid() {
            let dto = CreateCurrencyDto {
                code: "".to_string(),
                name: "valid".to_string(),
                symbol: None,
                decimal_places: 1,
                exchange_rate: 1.0,
                active: true,
            };
            assert!(dto.validate().is_err());
        }
    }

    mod update_currency_dto_tests {
        use super::*;

        #[test]
        fn test_update_currency_dto_all_none_valid() {
            let dto = UpdateCurrencyDto {
                code: None,
                name: None,
                symbol: None,
                decimal_places: None,
                exchange_rate: None,
                active: None,
            };
            assert!(dto.validate().is_ok());
        }

        #[test]
        fn test_update_currency_dto_deserialization() {
            let json = r#"{}"#;
            let result: Result<UpdateCurrencyDto, _> = serde_json::from_str(json);
            assert!(result.is_ok());
        }
    }
}
