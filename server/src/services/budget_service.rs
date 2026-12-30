use bson::{doc, oid::ObjectId, DateTime as BsonDateTime};
use futures::TryStreamExt;
use mongodb::{Collection, Database};

use crate::db::MongoPool;
use crate::dto::{CreateBudgetDto, PageRequest, UpdateBudgetDto};
use crate::errors::AppError;
use crate::models::{Budget, Category, User, Wallet};

pub struct BudgetService;

impl BudgetService {
    fn collection(db: &Database) -> Collection<Budget> {
        db.collection::<Budget>("budget")
    }

    /// Find all budgets with pagination
    pub async fn find_all(
        db: &MongoPool,
        page_request: &PageRequest,
    ) -> Result<(Vec<Budget>, i64), AppError> {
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
            "budgetPeriod" => "budget_period",
            "startDate" => "start_date",
            "endDate" => "end_date",
            "alertThresholdPercent" => "alert_threshold_percent",
            "notifyEnabled" => "notify_enabled",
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

        let results: Vec<Budget> = cursor
            .try_collect()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok((results, total as i64))
    }

    /// Find budget by ID
    pub async fn find_by_id(db: &MongoPool, id: ObjectId) -> Result<Budget, AppError> {
        let collection = Self::collection(db);

        collection
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("Budget {} not found", id)))
    }

    /// Create a new budget
    pub async fn create(
        db: &MongoPool,
        dto: CreateBudgetDto,
        created_by: &str,
    ) -> Result<Budget, AppError> {
        let collection = Self::collection(db);
        let now = BsonDateTime::now();

        let new_entity = Budget {
            id: None,
            name: dto.name,
            amount: dto.amount,
            budget_period: dto.budget_period,
            start_date: dto.start_date,
            end_date: dto.end_date,
            alert_threshold_percent: dto.alert_threshold_percent,
            notify_enabled: dto.notify_enabled,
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

    /// Update an existing budget
    pub async fn update(
        db: &MongoPool,
        id: ObjectId,
        dto: UpdateBudgetDto,
        modified_by: &str,
    ) -> Result<Budget, AppError> {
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
        if let Some(val) = dto.budget_period {
            update_doc.insert("budget_period", val);
        }
        if let Some(val) = dto.start_date {
            update_doc.insert("start_date", val.to_string());
        }
        if let Some(val) = dto.end_date {
            update_doc.insert("end_date", val.to_string());
        }
        if let Some(val) = dto.alert_threshold_percent {
            update_doc.insert("alert_threshold_percent", val);
        }
        if let Some(val) = dto.notify_enabled {
            update_doc.insert("notify_enabled", val);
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

    /// Delete a budget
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
    fn test_budget_service_struct() {
        // Verify BudgetService can be instantiated
        let _service = BudgetService;
    }
}
