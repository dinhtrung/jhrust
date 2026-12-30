use bson::{oid::ObjectId, DateTime as BsonDateTime};
use serde::{Deserialize, Serialize};

/// RecurringTransaction entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurringTransaction {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    pub amount: f64,
    pub frequency: String,
    pub interval_count: i32,
    pub next_run_date: chrono::NaiveDate,
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<ObjectId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_id: Option<ObjectId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<ObjectId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<BsonDateTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<BsonDateTime>,
}

/// New RecurringTransaction for insertion (without ID)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewRecurringTransaction {
    pub name: String,
    pub amount: f64,
    pub frequency: String,
    pub interval_count: i32,
    pub next_run_date: chrono::NaiveDate,
    pub active: bool,
    pub note: Option<String>,
    pub category_id: Option<ObjectId>,
    pub wallet_id: Option<ObjectId>,
    pub owner_id: Option<ObjectId>,
    pub created_by: Option<String>,
    pub created_date: Option<BsonDateTime>,
    pub last_modified_by: Option<String>,
    pub last_modified_date: Option<BsonDateTime>,
}

/// RecurringTransaction update document
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateRecurringTransaction {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_count: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_run_date: Option<chrono::NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<Option<ObjectId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_id: Option<Option<ObjectId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Option<ObjectId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<BsonDateTime>,
}

impl RecurringTransaction {
    /// Get the entity's ID as a hex string
    pub fn id_str(&self) -> String {
        self.id.map(|id| id.to_hex()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recurring_transaction_clone() {
        let entity = RecurringTransaction {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            amount: 42.5,
            frequency: "test".to_string(),
            interval_count: 42,
            next_run_date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            active: true,
            note: None,
            category_id: None,
            wallet_id: None,
            owner_id: None,
            created_by: Some("system".to_string()),
            created_date: Some(BsonDateTime::now()),
            last_modified_by: None,
            last_modified_date: None,
        };
        let cloned = entity.clone();
        assert_eq!(entity.id, cloned.id);
    }

    #[test]
    fn test_recurring_transaction_debug() {
        let entity = RecurringTransaction {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            amount: 42.5,
            frequency: "test".to_string(),
            interval_count: 42,
            next_run_date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            active: true,
            note: None,
            category_id: None,
            wallet_id: None,
            owner_id: None,
            created_by: None,
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        let debug_str = format!("{:?}", entity);
        assert!(debug_str.contains("RecurringTransaction"));
    }

    #[test]
    fn test_new_recurring_transaction_creation() {
        let new_entity = NewRecurringTransaction {
            name: "test".to_string(),
            amount: 42.5,
            frequency: "test".to_string(),
            interval_count: 42,
            next_run_date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            active: true,
            note: None,
            category_id: None,
            wallet_id: None,
            owner_id: None,
            created_by: Some("test_user".to_string()),
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        assert_eq!(new_entity.created_by, Some("test_user".to_string()));
    }

    #[test]
    fn test_update_recurring_transaction_default() {
        let update = UpdateRecurringTransaction::default();
        assert!(update.last_modified_by.is_none());
    }

    #[test]
    fn test_recurring_transaction_serialization() {
        let entity = RecurringTransaction {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            amount: 42.5,
            frequency: "test".to_string(),
            interval_count: 42,
            next_run_date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            active: true,
            note: None,
            category_id: None,
            wallet_id: None,
            owner_id: None,
            created_by: None,
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        let json = serde_json::to_string(&entity).unwrap();
        assert!(json.contains("\"_id\""));
    }

    #[test]
    fn test_recurring_transaction_id_str() {
        let entity = RecurringTransaction {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            amount: 42.5,
            frequency: "test".to_string(),
            interval_count: 42,
            next_run_date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            active: true,
            note: None,
            category_id: None,
            wallet_id: None,
            owner_id: None,
            created_by: None,
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        let id_str = entity.id_str();
        assert_eq!(id_str.len(), 24); // ObjectId hex string length
    }
}
