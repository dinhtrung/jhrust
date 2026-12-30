use bson::{doc, oid::ObjectId, DateTime as BsonDateTime};
use futures::TryStreamExt;
use mongodb::{Collection, Database};

use crate::db::MongoPool;
use crate::dto::{CreateTransactionDto, PageRequest, UpdateTransactionDto};
use crate::errors::AppError;
use crate::models::{Category, Event, Transaction, User, Wallet};

pub struct TransactionService;

impl TransactionService {
    fn collection(db: &Database) -> Collection<Transaction> {
        db.collection::<Transaction>("transaction")
    }

    /// Find all transactions with pagination
    pub async fn find_all(
        db: &MongoPool,
        page_request: &PageRequest,
    ) -> Result<(Vec<Transaction>, i64), AppError> {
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
            "note" => "note",
            "amount" => "amount",
            "transactionDate" => "transaction_date",
            "currencyCode" => "currency_code",
            "excludeReport" => "exclude_report",
            "transactionType" => "transaction_type",
            "transferGroupId" => "transfer_group_id",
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

        let results: Vec<Transaction> = cursor
            .try_collect()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok((results, total as i64))
    }

    /// Find transaction by ID
    pub async fn find_by_id(db: &MongoPool, id: ObjectId) -> Result<Transaction, AppError> {
        let collection = Self::collection(db);

        collection
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("Transaction {} not found", id)))
    }

    /// Create a new transaction
    pub async fn create(
        db: &MongoPool,
        dto: CreateTransactionDto,
        created_by: &str,
    ) -> Result<Transaction, AppError> {
        let collection = Self::collection(db);
        let now = BsonDateTime::now();

        let new_entity = Transaction {
            id: None,
            note: dto.note,
            amount: dto.amount,
            transaction_date: dto.transaction_date,
            currency_code: dto.currency_code,
            exclude_report: dto.exclude_report,
            transaction_type: dto.transaction_type,
            transfer_group_id: dto.transfer_group_id,
            category_id: dto.category_id,
            wallet_id: dto.wallet_id,
            event_id: dto.event_id,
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

    /// Update an existing transaction
    pub async fn update(
        db: &MongoPool,
        id: ObjectId,
        dto: UpdateTransactionDto,
        modified_by: &str,
    ) -> Result<Transaction, AppError> {
        let collection = Self::collection(db);
        let now = BsonDateTime::now();

        // Build update document dynamically
        let mut update_doc = doc! {
            "last_modified_by": modified_by,
            "last_modified_date": now,
        };

        if let Some(val) = dto.note {
            update_doc.insert("note", val);
        }
        if let Some(val) = dto.amount {
            update_doc.insert("amount", val);
        }
        if let Some(val) = dto.transaction_date {
            update_doc.insert("transaction_date", val);
        }
        if let Some(val) = dto.currency_code {
            update_doc.insert("currency_code", val);
        }
        if let Some(val) = dto.exclude_report {
            update_doc.insert("exclude_report", val);
        }
        if let Some(val) = dto.transaction_type {
            update_doc.insert("transaction_type", val);
        }
        if let Some(val) = dto.transfer_group_id {
            update_doc.insert("transfer_group_id", val);
        }
        if let Some(val) = dto.category_id {
            match val {
                Some(oid) => update_doc.insert("category_id", oid),
                None => update_doc.insert("category_id", bson::Bson::Null),
            };
        }
        if let Some(val) = dto.wallet_id {
            match val {
                Some(oid) => update_doc.insert("wallet_id", oid),
                None => update_doc.insert("wallet_id", bson::Bson::Null),
            };
        }
        if let Some(val) = dto.event_id {
            match val {
                Some(oid) => update_doc.insert("event_id", oid),
                None => update_doc.insert("event_id", bson::Bson::Null),
            };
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

    /// Delete a transaction
    pub async fn delete(db: &MongoPool, id: ObjectId) -> Result<(), AppError> {
        let collection = Self::collection(db);

        collection
            .delete_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(())
    }

    /// Find related category by ID
    pub async fn find_category_by_id(
        db: &MongoPool,
        id: ObjectId,
    ) -> Result<Option<Category>, AppError> {
        let collection = db.collection::<Category>("category");

        collection
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    /// Find related wallet by ID
    pub async fn find_wallet_by_id(
        db: &MongoPool,
        id: ObjectId,
    ) -> Result<Option<Wallet>, AppError> {
        let collection = db.collection::<Wallet>("wallet");

        collection
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    /// Find related event by ID
    pub async fn find_event_by_id(db: &MongoPool, id: ObjectId) -> Result<Option<Event>, AppError> {
        let collection = db.collection::<Event>("event");

        collection
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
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
    fn test_transaction_service_struct() {
        // Verify TransactionService can be instantiated
        let _service = TransactionService;
    }
}
