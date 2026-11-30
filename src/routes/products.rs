use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{Category, Product, ProductDetailResponse, ProductQuery, ProductVariant},
    routes::auth::AppState,
};

pub async fn list_categories(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let categories = sqlx::query_as::<_, Category>(
        "SELECT id, name, slug, icon_url, parent_id, created_at FROM categories ORDER BY name ASC",
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(json!({
        "success": true,
        "count": categories.len(),
        "categories": categories
    })))
}

pub async fn list_products(
    State(state): State<AppState>,
    Query(query): Query<ProductQuery>,
) -> Result<Json<Value>, AppError> {
    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let offset = query.offset.unwrap_or(0).max(0);

    let mut sql = String::from(
        r#"
        SELECT 
            id, category_id, title, description,
            base_price::float8 AS base_price,
            discount_percent, thumbnail_url,
            sold_count, rating::float8 AS rating,
            review_count, is_flash_sale, flash_sale_end,
            created_at, updated_at
        FROM products
        WHERE 1=1
        "#,
    );

    if query.category_id.is_some() {
        sql.push_str(" AND category_id = $1");
    }
    if let Some(flash) = query.is_flash_sale {
        if flash {
            sql.push_str(" AND is_flash_sale = TRUE AND (flash_sale_end IS NULL OR flash_sale_end > NOW())");
        }
    }
    if query.search.is_some() {
        sql.push_str(" AND (title ILIKE $2 OR description ILIKE $2)");
    }

    sql.push_str(" ORDER BY is_flash_sale DESC, sold_count DESC, created_at DESC LIMIT $3 OFFSET $4");

    let search_pattern = query.search.as_ref().map(|s| format!("%{}%", s));

    let products = sqlx::query_as::<_, Product>(&sql)
        .bind(query.category_id)
        .bind(search_pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&state.db)
        .await?;

    Ok(Json(json!({
        "success": true,
        "count": products.len(),
        "products": products
    })))
}

pub async fn get_flash_deals(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let products = sqlx::query_as::<_, Product>(
        r#"
        SELECT 
            id, category_id, title, description,
            base_price::float8 AS base_price,
            discount_percent, thumbnail_url,
            sold_count, rating::float8 AS rating,
            review_count, is_flash_sale, flash_sale_end,
            created_at, updated_at
        FROM products
        WHERE is_flash_sale = TRUE AND (flash_sale_end IS NULL OR flash_sale_end > NOW())
        ORDER BY discount_percent DESC, sold_count DESC
        LIMIT 10
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(json!({
        "success": true,
        "count": products.len(),
        "deals": products
    })))
}

pub async fn get_product_detail(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ProductDetailResponse>, AppError> {
    let product = sqlx::query_as::<_, Product>(
        r#"
        SELECT 
            id, category_id, title, description,
            base_price::float8 AS base_price,
            discount_percent, thumbnail_url,
            sold_count, rating::float8 AS rating,
            review_count, is_flash_sale, flash_sale_end,
            created_at, updated_at
        FROM products
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Product with id {} not found", id)))?;

    let variants = sqlx::query_as::<_, ProductVariant>(
        r#"
        SELECT 
            id, product_id, sku, title,
            price::float8 AS price,
            stock_quantity, image_url, attributes,
            created_at
        FROM product_variants
        WHERE product_id = $1
        ORDER BY price ASC
        "#,
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    let category = if let Some(cat_id) = product.category_id {
        sqlx::query_as::<_, Category>(
            "SELECT id, name, slug, icon_url, parent_id, created_at FROM categories WHERE id = $1",
        )
        .bind(cat_id)
        .fetch_optional(&state.db)
        .await?
    } else {
        None
    };

    Ok(Json(ProductDetailResponse {
        product,
        variants,
        category,
    }))
}
