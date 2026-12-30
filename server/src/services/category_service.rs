use bson::{doc, oid::ObjectId, DateTime as BsonDateTime};
use futures::TryStreamExt;
use mongodb::{Collection, Database};

use crate::db::MongoPool;
use crate::dto::{CreateCategoryDto, PageRequest, UpdateCategoryDto};
use crate::errors::AppError;
use crate::models::Category;

pub struct CategoryService;

impl CategoryService {
    fn collection(db: &Database) -> Collection<Category> {
        db.collection::<Category>("category")
    }

    /// Find all categories with pagination
    pub async fn find_all(
        db: &MongoPool,
        page_request: &PageRequest,
    ) -> Result<(Vec<Category>, i64), AppError> {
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
            "categoryType" => "category_type",
            "icon" => "icon",
            "color" => "color",
            "sortOrder" => "sort_order",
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

        let results: Vec<Category> = cursor
            .try_collect()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Ok((results, total as i64))
    }

    /// Find category by ID
    pub async fn find_by_id(db: &MongoPool, id: ObjectId) -> Result<Category, AppError> {
        let collection = Self::collection(db);

        collection
            .find_one(doc! { "_id": id })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("Category {} not found", id)))
    }

    /// Create a new category
    pub async fn create(
        db: &MongoPool,
        dto: CreateCategoryDto,
        created_by: &str,
    ) -> Result<Category, AppError> {
        let collection = Self::collection(db);
        let now = BsonDateTime::now();

        let new_entity = Category {
            id: None,
            name: dto.name,
            category_type: dto.category_type,
            icon: dto.icon,
            color: dto.color,
            sort_order: dto.sort_order,
            archived: dto.archived,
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

    /// Update an existing category
    pub async fn update(
        db: &MongoPool,
        id: ObjectId,
        dto: UpdateCategoryDto,
        modified_by: &str,
    ) -> Result<Category, AppError> {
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
        if let Some(val) = dto.category_type {
            update_doc.insert("category_type", val);
        }
        if let Some(val) = dto.icon {
            update_doc.insert("icon", val);
        }
        if let Some(val) = dto.color {
            update_doc.insert("color", val);
        }
        if let Some(val) = dto.sort_order {
            update_doc.insert("sort_order", val);
        }
        if let Some(val) = dto.archived {
            update_doc.insert("archived", val);
        }

        collection
            .update_one(doc! { "_id": id }, doc! { "$set": update_doc })
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Self::find_by_id(db, id).await
    }

    /// Delete a category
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
    fn test_category_service_struct() {
        // Verify CategoryService can be instantiated
        let _service = CategoryService;
    }
}
