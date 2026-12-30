use bson::{oid::ObjectId, DateTime as BsonDateTime};
use serde::{Deserialize, Serialize};

/// Transaction entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub amount: f64,
    pub transaction_date: bson::DateTime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
    pub exclude_report: bool,
    pub transaction_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_group_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<ObjectId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_id: Option<ObjectId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<ObjectId>,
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

/// New Transaction for insertion (without ID)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewTransaction {
    pub note: Option<String>,
    pub amount: f64,
    pub transaction_date: bson::DateTime,
    pub currency_code: Option<String>,
    pub exclude_report: bool,
    pub transaction_type: String,
    pub transfer_group_id: Option<String>,
    pub category_id: Option<ObjectId>,
    pub wallet_id: Option<ObjectId>,
    pub event_id: Option<ObjectId>,
    pub owner_id: Option<ObjectId>,
    pub created_by: Option<String>,
    pub created_date: Option<BsonDateTime>,
    pub last_modified_by: Option<String>,
    pub last_modified_date: Option<BsonDateTime>,
}

/// Transaction update document
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateTransaction {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_date: Option<bson::DateTime>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_report: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer_group_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<Option<ObjectId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_id: Option<Option<ObjectId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<Option<ObjectId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Option<ObjectId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<BsonDateTime>,
}

impl Transaction {
    /// Get the entity's ID as a hex string
    pub fn id_str(&self) -> String {
        self.id.map(|id| id.to_hex()).unwrap_or_default()
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transaction_clone() {
        let entity = Transaction {
            id: Some(ObjectId::new()),
            note: None,
            amount: 42.5,
            transaction_date: BsonDateTime::now(),
            currency_code: None,
            exclude_report: true,
            transaction_type: "test".to_string(),
            transfer_group_id: None,
            category_id: None,
            wallet_id: None,
            event_id: None,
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
    fn test_transaction_debug() {
        let entity = Transaction {
            id: Some(ObjectId::new()),
            note: None,
            amount: 42.5,
            transaction_date: BsonDateTime::now(),
            currency_code: None,
            exclude_report: true,
            transaction_type: "test".to_string(),
            transfer_group_id: None,
            category_id: None,
            wallet_id: None,
            event_id: None,
            owner_id: None,
            created_by: None,
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        let debug_str = format!("{:?}", entity);
        assert!(debug_str.contains("Transaction"));
    }

    #[test]
    fn test_new_transaction_creation() {
        let new_entity = NewTransaction {
            note: None,
            amount: 42.5,
            transaction_date: BsonDateTime::now(),
            currency_code: None,
            exclude_report: true,
            transaction_type: "test".to_string(),
            transfer_group_id: None,
            category_id: None,
            wallet_id: None,
            event_id: None,
            owner_id: None,
            created_by: Some("test_user".to_string()),
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        assert_eq!(new_entity.created_by, Some("test_user".to_string()));
    }

    #[test]
    fn test_update_transaction_default() {
        let update = UpdateTransaction::default();
        assert!(update.last_modified_by.is_none());
    }

    #[test]
    fn test_transaction_serialization() {
        let entity = Transaction {
            id: Some(ObjectId::new()),
            note: None,
            amount: 42.5,
            transaction_date: BsonDateTime::now(),
            currency_code: None,
            exclude_report: true,
            transaction_type: "test".to_string(),
            transfer_group_id: None,
            category_id: None,
            wallet_id: None,
            event_id: None,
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
    fn test_transaction_id_str() {
        let entity = Transaction {
            id: Some(ObjectId::new()),
            note: None,
            amount: 42.5,
            transaction_date: BsonDateTime::now(),
            currency_code: None,
            exclude_report: true,
            transaction_type: "test".to_string(),
            transfer_group_id: None,
            category_id: None,
            wallet_id: None,
            event_id: None,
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
