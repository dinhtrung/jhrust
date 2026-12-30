use bson::{oid::ObjectId, DateTime as BsonDateTime};
use serde::{Deserialize, Serialize};

/// Wallet entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Wallet {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    pub wallet_type: String,
    pub currency_code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_balance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_balance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_limit: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_day: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_due_day: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub exclude_from_report: bool,
    pub archived: bool,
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

/// New Wallet for insertion (without ID)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewWallet {
    pub name: String,
    pub wallet_type: String,
    pub currency_code: String,
    pub initial_balance: Option<f64>,
    pub current_balance: Option<f64>,
    pub credit_limit: Option<f64>,
    pub statement_day: Option<i32>,
    pub payment_due_day: Option<i32>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub exclude_from_report: bool,
    pub archived: bool,
    pub owner_id: Option<ObjectId>,
    pub created_by: Option<String>,
    pub created_date: Option<BsonDateTime>,
    pub last_modified_by: Option<String>,
    pub last_modified_date: Option<BsonDateTime>,
}

/// Wallet update document
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateWallet {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_balance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_balance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_limit: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement_day: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_due_day: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_from_report: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Option<ObjectId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified_date: Option<BsonDateTime>,
}

impl Wallet {
    /// Get the entity's ID as a hex string
    pub fn id_str(&self) -> String {
        self.id.map(|id| id.to_hex()).unwrap_or_default()
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallet_clone() {
        let entity = Wallet {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            wallet_type: "test".to_string(),
            currency_code: "test".to_string(),
            initial_balance: None,
            current_balance: None,
            credit_limit: None,
            statement_day: None,
            payment_due_day: None,
            icon: None,
            color: None,
            exclude_from_report: true,
            archived: true,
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
    fn test_wallet_debug() {
        let entity = Wallet {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            wallet_type: "test".to_string(),
            currency_code: "test".to_string(),
            initial_balance: None,
            current_balance: None,
            credit_limit: None,
            statement_day: None,
            payment_due_day: None,
            icon: None,
            color: None,
            exclude_from_report: true,
            archived: true,
            owner_id: None,
            created_by: None,
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        let debug_str = format!("{:?}", entity);
        assert!(debug_str.contains("Wallet"));
    }

    #[test]
    fn test_new_wallet_creation() {
        let new_entity = NewWallet {
            name: "test".to_string(),
            wallet_type: "test".to_string(),
            currency_code: "test".to_string(),
            initial_balance: None,
            current_balance: None,
            credit_limit: None,
            statement_day: None,
            payment_due_day: None,
            icon: None,
            color: None,
            exclude_from_report: true,
            archived: true,
            owner_id: None,
            created_by: Some("test_user".to_string()),
            created_date: None,
            last_modified_by: None,
            last_modified_date: None,
        };
        assert_eq!(new_entity.created_by, Some("test_user".to_string()));
    }

    #[test]
    fn test_update_wallet_default() {
        let update = UpdateWallet::default();
        assert!(update.last_modified_by.is_none());
    }

    #[test]
    fn test_wallet_serialization() {
        let entity = Wallet {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            wallet_type: "test".to_string(),
            currency_code: "test".to_string(),
            initial_balance: None,
            current_balance: None,
            credit_limit: None,
            statement_day: None,
            payment_due_day: None,
            icon: None,
            color: None,
            exclude_from_report: true,
            archived: true,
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
    fn test_wallet_id_str() {
        let entity = Wallet {
            id: Some(ObjectId::new()),
            name: "test".to_string(),
            wallet_type: "test".to_string(),
            currency_code: "test".to_string(),
            initial_balance: None,
            current_balance: None,
            credit_limit: None,
            statement_day: None,
            payment_due_day: None,
            icon: None,
            color: None,
            exclude_from_report: true,
            archived: true,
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
