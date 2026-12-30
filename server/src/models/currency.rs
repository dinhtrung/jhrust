use bson::{oid::ObjectId, DateTime as BsonDateTime};
use serde::{Deserialize, Serialize};

/// Currency entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Currency {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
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
    pub created_date: Option<BsonDateTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<BsonDateTime>,
}

/// New Currency for insertion (without ID)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewCurrency {
    pub code: String,
    pub name: String,
    pub symbol: Option<String>,
    pub decimal_places: i32,
    pub exchange_rate: f64,
    pub active: bool,
    pub created_by: Option<String>,
    pub created_date: Option<BsonDateTime>,
    pub last_modified_by: Option<String>,
    pub last_modified_date: Option<BsonDateTime>,
}

/// Currency update document
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateCurrency {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decimal_places: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<BsonDateTime>,
}

impl Currency {
    /// Get the entity's ID as a hex string
    pub fn id_str(&self) -> String {
        self.id.map(|id| id.to_hex()).unwrap_or_default()
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_currency_clone() {
        let entity = Currency {
            id: Some(ObjectId::new()),
            code: "test".to_string(),
            name: "test".to_string(),
            symbol: None,
            decimal_places: 42,
            exchange_rate: 42.5,
            active: true,
            created_by: Some("system".to_string()),
            created_date: Some(BsonDateTime::now()),
            last_modified_by: None,
            last_modified_date: None,
        };
        let cloned = entity.clone();
        assert_eq!(entity.id, cloned.id);
    }

    #[test]
    fn test_currency_debug() {
        let entity = Currency {
            id: Some(ObjectId::new()),
            code: "test".to_string(),
            name: "test".to_string(),
            symbol: None,
            decimal_places: 42,
            exchange_rate: 42.5,
            active: true,
            created_by: None,
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        let debug_str = format!("{:?}", entity);
        assert!(debug_str.contains("Currency"));
    }

    #[test]
    fn test_new_currency_creation() {
        let new_entity = NewCurrency {
            code: "test".to_string(),
            name: "test".to_string(),
            symbol: None,
            decimal_places: 42,
            exchange_rate: 42.5,
            active: true,
            created_by: Some("test_user".to_string()),
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        assert_eq!(new_entity.created_by, Some("test_user".to_string()));
    }

    #[test]
    fn test_update_currency_default() {
        let update = UpdateCurrency::default();
        assert!(update.last_modified_by.is_none());
    }

    #[test]
    fn test_currency_serialization() {
        let entity = Currency {
            id: Some(ObjectId::new()),
            code: "test".to_string(),
            name: "test".to_string(),
            symbol: None,
            decimal_places: 42,
            exchange_rate: 42.5,
            active: true,
            created_by: None,
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        let json = serde_json::to_string(&entity).unwrap();
        assert!(json.contains("\"_id\""));
    }

    #[test]
    fn test_currency_id_str() {
        let entity = Currency {
            id: Some(ObjectId::new()),
            code: "test".to_string(),
            name: "test".to_string(),
            symbol: None,
            decimal_places: 42,
            exchange_rate: 42.5,
            active: true,
            created_by: None,
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        let id_str = entity.id_str();
        assert_eq!(id_str.len(), 24); // ObjectId hex string length
    }
}
