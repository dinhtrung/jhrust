use bson::{oid::ObjectId, DateTime as BsonDateTime};
use serde::{Deserialize, Serialize};

/// Budget entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Budget {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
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

/// New Budget for insertion (without ID)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewBudget {
    pub name: String,
    pub amount: f64,
    pub budget_period: String,
    pub start_date: chrono::NaiveDate,
    pub end_date: Option<chrono::NaiveDate>,
    pub alert_threshold_percent: Option<i32>,
    pub notify_enabled: bool,
    pub category_id: Option<ObjectId>,
    pub wallet_id: Option<ObjectId>,
    pub owner_id: Option<ObjectId>,
    pub created_by: Option<String>,
    pub created_date: Option<BsonDateTime>,
    pub last_modified_by: Option<String>,
    pub last_modified_date: Option<BsonDateTime>,
}

/// Budget update document
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateBudget {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_threshold_percent: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_enabled: Option<bool>,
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

impl Budget {
    /// Get the entity's ID as a hex string
    pub fn id_str(&self) -> String {
        self.id.map(|id| id.to_hex()).unwrap_or_default()
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_budget_clone() {
        let entity = Budget {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            amount: 42.5,
            budget_period: "test".to_string(),
            start_date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end_date: None,
            alert_threshold_percent: None,
            notify_enabled: true,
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
    fn test_budget_debug() {
        let entity = Budget {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            amount: 42.5,
            budget_period: "test".to_string(),
            start_date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end_date: None,
            alert_threshold_percent: None,
            notify_enabled: true,
            category_id: None,
            wallet_id: None,
            owner_id: None,
            created_by: None,
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        let debug_str = format!("{:?}", entity);
        assert!(debug_str.contains("Budget"));
    }

    #[test]
    fn test_new_budget_creation() {
        let new_entity = NewBudget {
            name: "test".to_string(),
            amount: 42.5,
            budget_period: "test".to_string(),
            start_date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end_date: None,
            alert_threshold_percent: None,
            notify_enabled: true,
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
    fn test_update_budget_default() {
        let update = UpdateBudget::default();
        assert!(update.last_modified_by.is_none());
    }

    #[test]
    fn test_budget_serialization() {
        let entity = Budget {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            amount: 42.5,
            budget_period: "test".to_string(),
            start_date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end_date: None,
            alert_threshold_percent: None,
            notify_enabled: true,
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
    fn test_budget_id_str() {
        let entity = Budget {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            amount: 42.5,
            budget_period: "test".to_string(),
            start_date: chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end_date: None,
            alert_threshold_percent: None,
            notify_enabled: true,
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
