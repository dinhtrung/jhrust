use bson::{doc, oid::ObjectId, DateTime as BsonDateTime};
use futures::TryStreamExt;
use mongodb::{Collection, Database};

use crate::db::MongoPool;
use crate::dto::{CreateWalletDto, PageRequest, UpdateWalletDto};
use crate::errors::AppError;
use crate::models::{User, Wallet};

pub struct WalletService;

impl WalletService {
    fn collection(db: &Database) -> Collection<Wallet> {
        db.collection::<Wallet>("wallet")
    }

    /// Find all wallets with pagination
    pub async fn find_all(
        db: &MongoPool,
        page_request: &PageRequest,
    ) -> Result<(Vec<Wallet>, i64), AppError> {
        let collection = Self::collection(db);
        let page = page_request.page.unwrap_or(0) as u64;
        let size = page_request.size.unwrap_or(20).min(100);
        let skip = page * size as u64;

        // Get total count
        let total = collection
            .count_documents(doc! {})
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        // Build sort document
        let (sort_field, sort_dir) = page_request.primary_sort().unwrap_or(("_id", "asc"));
        let sort_order = if sort_dir.eq_ignore_ascii_case("desc") {
            -1
        } else {
            1
        };

        // Map camelCase field names to snake_case for MongoDB. Bug #20b
        // fix (1-a.5.4): the audit-field arms (`createdDate`, `lastModifiedDate`)
        // are only emitted when the entity doesn't already have them as
        // user-defined fields. Without the guard, an entity with its own
        // `createdDate` (e.g. Customer) gets a duplicate match arm and the
        // generated code fails clippy with "unreachable pattern".
        let mongo_sort_field = match sort_field {
            "name" => "name",
            "walletType" => "wallet_type",
            "currencyCode" => "currency_code",
            "initialBalance" => "initial_balance",
            "currentBalance" => "current_balance",
            "creditLimit" => "credit_limit",
            "statementDay" => "statement_day",
            "paymentDueDay" => "payment_due_day",
            "icon" => "icon",
            "color" => "color",
            "excludeFromReport" => "exclude_from_report",
            "archived" => "archived",
            "createdDate" => "created_date",
            "lastModifiedDate" => "last_modified_date",
            _ => sort_field,
        };

        let sort_doc = doc! { mongo_sort_field: sort_order };

        // Execute query with pagination
        let cursor = collection
            .find(doc! {})
            .sort(sort_doc)
            .skip(skip)
            .limit(size)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let results: Vec<Wallet> = cursor
            .try_collect()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok((results, total as i64))
    }

    /// Find wallet by ID
    pub async fn find_by_id(db: &MongoPool, id: ObjectId) -> Result<Wallet, AppError> {
        let collection = Self::collection(db);

        collection
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("Wallet {} not found", id)))
    }

    /// Create a new wallet
    pub async fn create(
        db: &MongoPool,
        dto: CreateWalletDto,
        created_by: &str,
    ) -> Result<Wallet, AppError> {
        let collection = Self::collection(db);
        let now = BsonDateTime::now();

        let new_entity = Wallet {
            id: None,
            name: dto.name,
            wallet_type: dto.wallet_type,
            currency_code: dto.currency_code,
            initial_balance: dto.initial_balance,
            current_balance: dto.current_balance,
            credit_limit: dto.credit_limit,
            statement_day: dto.statement_day,
            payment_due_day: dto.payment_due_day,
            icon: dto.icon,
            color: dto.color,
            exclude_from_report: dto.exclude_from_report,
            archived: dto.archived,
            owner_id: dto.owner_id,
            created_by: Some(created_by.to_string()),
            created_date: Some(now),
            last_modified_by: Some(created_by.to_string()),
            last_modified_date: Some(now),
        };

        let result = collection
            .insert_one(&new_entity)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let id = result
            .inserted_id
            .as_object_id()
            .ok_or_else(|| AppError::Internal("Failed to get inserted ID".to_string()))?;

        Self::find_by_id(db, id).await
    }

    /// Update an existing wallet
    pub async fn update(
        db: &MongoPool,
        id: ObjectId,
        dto: UpdateWalletDto,
        modified_by: &str,
    ) -> Result<Wallet, AppError> {
        let collection = Self::collection(db);
        let now = BsonDateTime::now();

        // Build update document dynamically
        let mut update_doc = doc! {
            "last_modified_by": modified_by,
            "last_modified_date": now,
        };

        if let Some(val) = dto.name {
            update_doc.insert("name", val);
        }
        if let Some(val) = dto.wallet_type {
            update_doc.insert("wallet_type", val);
        }
        if let Some(val) = dto.currency_code {
            update_doc.insert("currency_code", val);
        }
        if let Some(val) = dto.initial_balance {
            update_doc.insert("initial_balance", val);
        }
        if let Some(val) = dto.current_balance {
            update_doc.insert("current_balance", val);
        }
        if let Some(val) = dto.credit_limit {
            update_doc.insert("credit_limit", val);
        }
        if let Some(val) = dto.statement_day {
            update_doc.insert("statement_day", val);
        }
        if let Some(val) = dto.payment_due_day {
            update_doc.insert("payment_due_day", val);
        }
        if let Some(val) = dto.icon {
            update_doc.insert("icon", val);
        }
        if let Some(val) = dto.color {
            update_doc.insert("color", val);
        }
        if let Some(val) = dto.exclude_from_report {
            update_doc.insert("exclude_from_report", val);
        }
        if let Some(val) = dto.archived {
            update_doc.insert("archived", val);
        }
        if let Some(val) = dto.owner_id {
            match val {
                Some(oid) => update_doc.insert("owner_id", oid),
                None => update_doc.insert("owner_id", bson::Bson::Null),
            };
        }

        collection
            .update_one(doc! { "_id": id }, doc! { "$set": update_doc })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Self::find_by_id(db, id).await
    }

    /// Delete a wallet
    pub async fn delete(db: &MongoPool, id: ObjectId) -> Result<(), AppError> {
        let collection = Self::collection(db);

        collection
            .delete_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(())
    }

    /// Find related owner by ID
    pub async fn find_owner_by_id(db: &MongoPool, id: ObjectId) -> Result<Option<User>, AppError> {
        let collection = db.collection::<User>("jhi_user");

        collection
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallet_service_struct() {
        // Verify WalletService can be instantiated
        let _service = WalletService;
    }
}
