use bson::{doc, oid::ObjectId, DateTime as BsonDateTime};
use futures::TryStreamExt;
use mongodb::{Collection, Database};

use crate::db::MongoPool;
use crate::dto::{CreateCurrencyDto, PageRequest, UpdateCurrencyDto};
use crate::errors::AppError;
use crate::models::Currency;

pub struct CurrencyService;

impl CurrencyService {
    fn collection(db: &Database) -> Collection<Currency> {
        db.collection::<Currency>("currency")
    }

    /// Find all currencies with pagination
    pub async fn find_all(
        db: &MongoPool,
        page_request: &PageRequest,
    ) -> Result<(Vec<Currency>, i64), AppError> {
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
            "code" => "code",
            "name" => "name",
            "symbol" => "symbol",
            "decimalPlaces" => "decimal_places",
            "exchangeRate" => "exchange_rate",
            "active" => "active",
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

        let results: Vec<Currency> = cursor
            .try_collect()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok((results, total as i64))
    }

    /// Find currency by ID
    pub async fn find_by_id(db: &MongoPool, id: ObjectId) -> Result<Currency, AppError> {
        let collection = Self::collection(db);

        collection
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("Currency {} not found", id)))
    }

    /// Create a new currency
    pub async fn create(
        db: &MongoPool,
        dto: CreateCurrencyDto,
        created_by: &str,
    ) -> Result<Currency, AppError> {
        let collection = Self::collection(db);
        let now = BsonDateTime::now();

        let new_entity = Currency {
            id: None,
            code: dto.code,
            name: dto.name,
            symbol: dto.symbol,
            decimal_places: dto.decimal_places,
            exchange_rate: dto.exchange_rate,
            active: dto.active,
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

    /// Update an existing currency
    pub async fn update(
        db: &MongoPool,
        id: ObjectId,
        dto: UpdateCurrencyDto,
        modified_by: &str,
    ) -> Result<Currency, AppError> {
        let collection = Self::collection(db);
        let now = BsonDateTime::now();

        // Build update document dynamically
        let mut update_doc = doc! {
            "last_modified_by": modified_by,
            "last_modified_date": now,
        };

        if let Some(val) = dto.code {
            update_doc.insert("code", val);
        }
        if let Some(val) = dto.name {
            update_doc.insert("name", val);
        }
        if let Some(val) = dto.symbol {
            update_doc.insert("symbol", val);
        }
        if let Some(val) = dto.decimal_places {
            update_doc.insert("decimal_places", val);
        }
        if let Some(val) = dto.exchange_rate {
            update_doc.insert("exchange_rate", val);
        }
        if let Some(val) = dto.active {
            update_doc.insert("active", val);
        }

        collection
            .update_one(doc! { "_id": id }, doc! { "$set": update_doc })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Self::find_by_id(db, id).await
    }

    /// Delete a currency
    pub async fn delete(db: &MongoPool, id: ObjectId) -> Result<(), AppError> {
        let collection = Self::collection(db);

        collection
            .delete_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_currency_service_struct() {
        // Verify CurrencyService can be instantiated
        let _service = CurrencyService;
    }
}
