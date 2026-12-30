use bson::{doc, oid::ObjectId, DateTime as BsonDateTime};
use futures::TryStreamExt;
use mongodb::{Collection, Database};

use crate::db::MongoPool;
use crate::dto::{CreateRecurringTransactionDto, PageRequest, UpdateRecurringTransactionDto};
use crate::errors::AppError;
use crate::models::{Category, RecurringTransaction, User, Wallet};

pub struct RecurringTransactionService;

impl RecurringTransactionService {
    fn collection(db: &Database) -> Collection<RecurringTransaction> {
        db.collection::<RecurringTransaction>("recurring_transaction")
    }

    /// Find all recurringTransactions with pagination
    pub async fn find_all(
        db: &MongoPool,
        page_request: &PageRequest,
    ) -> Result<(Vec<RecurringTransaction>, i64), AppError> {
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
            "amount" => "amount",
            "frequency" => "frequency",
            "intervalCount" => "interval_count",
            "nextRunDate" => "next_run_date",
            "active" => "active",
            "note" => "note",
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

        let results: Vec<RecurringTransaction> = cursor
            .try_collect()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok((results, total as i64))
    }

    /// Find recurringTransaction by ID
    pub async fn find_by_id(
        db: &MongoPool,
        id: ObjectId,
    ) -> Result<RecurringTransaction, AppError> {
        let collection = Self::collection(db);

        collection
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("RecurringTransaction {} not found", id)))
    }

    /// Create a new recurringTransaction
    pub async fn create(
        db: &MongoPool,
        dto: CreateRecurringTransactionDto,
        created_by: &str,
    ) -> Result<RecurringTransaction, AppError> {
        let collection = Self::collection(db);
        let now = BsonDateTime::now();

        let new_entity = RecurringTransaction {
            id: None,
            name: dto.name,
            amount: dto.amount,
            frequency: dto.frequency,
            interval_count: dto.interval_count,
            next_run_date: dto.next_run_date,
            active: dto.active,
            note: dto.note,
            category_id: dto.category_id,
            wallet_id: dto.wallet_id,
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

    /// Update an existing recurringTransaction
    pub async fn update(
        db: &MongoPool,
        id: ObjectId,
        dto: UpdateRecurringTransactionDto,
        modified_by: &str,
    ) -> Result<RecurringTransaction, AppError> {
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
        if let Some(val) = dto.amount {
            update_doc.insert("amount", val);
        }
        if let Some(val) = dto.frequency {
            update_doc.insert("frequency", val);
        }
        if let Some(val) = dto.interval_count {
            update_doc.insert("interval_count", val);
        }
        if let Some(val) = dto.next_run_date {
            update_doc.insert("next_run_date", val.to_string());
        }
        if let Some(val) = dto.active {
            update_doc.insert("active", val);
        }
        if let Some(val) = dto.note {
            update_doc.insert("note", val);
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

    /// Delete a recurringTransaction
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
    fn test_recurring_transaction_service_struct() {
        // Verify RecurringTransactionService can be instantiated
        let _service = RecurringTransactionService;
    }
}
