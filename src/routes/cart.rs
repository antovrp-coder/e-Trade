use axum::{
    extract::{Path, State},
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::AuthUser,
    models::{AddToCartRequest, CartItemDetail, CartSummary, UpdateCartItemRequest},
    routes::auth::AppState,
};

const FREE_SHIPPING_THRESHOLD: f64 = 25.00;

pub async fn get_cart(
    auth_user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<CartSummary>, AppError> {
    let items = sqlx::query_as::<_, CartItemDetail>(
        r#"
        SELECT 
            c.id, c.user_id, c.variant_id, c.quantity,
            p.id AS product_id, p.title AS product_title,
            v.title AS variant_title, v.sku,
            v.price::float8 AS price,
            v.stock_quantity,
            COALESCE(v.image_url, p.thumbnail_url) AS image_url
        FROM cart_items c
        JOIN product_variants v ON c.variant_id = v.id
        JOIN products p ON v.product_id = p.id
        WHERE c.user_id = $1
        ORDER BY c.created_at DESC
        "#,
    )
    .bind(auth_user.id)
    .fetch_all(&state.db)
    .await?;

    let mut total_items = 0;
    let mut subtotal = 0.0;

    for item in &items {
        total_items += item.quantity;
        subtotal += item.price * (item.quantity as f64);
    }

    // Round subtotal to 2 decimals
    subtotal = (subtotal * 100.0).round() / 100.0;
    let qualifies = subtotal >= FREE_SHIPPING_THRESHOLD;
    let amount_needed = if qualifies {
        0.0
    } else {
        ((FREE_SHIPPING_THRESHOLD - subtotal) * 100.0).round() / 100.0
    };

    Ok(Json(CartSummary {
        items,
        total_items,
        subtotal,
        free_shipping_threshold: FREE_SHIPPING_THRESHOLD,
        amount_for_free_shipping: amount_needed,
        qualifies_for_free_shipping: qualifies,
    }))
}

pub async fn add_to_cart(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<AddToCartRequest>,
) -> Result<Json<Value>, AppError> {
    if payload.quantity <= 0 {
        return Err(AppError::BadRequest("Quantity must be greater than zero".to_string()));
    }

    // Check variant stock
    let variant = sqlx::query_as::<_, (Uuid, i32)>(
        "SELECT id, stock_quantity FROM product_variants WHERE id = $1",
    )
    .bind(payload.variant_id)
    .fetch_optional(&state.db)
    .await?;

    let (_variant_id, stock_quantity) = variant.ok_or_else(|| AppError::NotFound("Product variant not found".to_string()))?;

    if stock_quantity < payload.quantity {
        return Err(AppError::BadRequest(format!(
            "Insufficient stock. Only {} available",
            stock_quantity
        )));
    }

    // Upsert into cart_items
    let item = sqlx::query_as::<_, (Uuid, i32)>(
        r#"
        INSERT INTO cart_items (user_id, variant_id, quantity)
        VALUES ($1, $2, $3)
        ON CONFLICT (user_id, variant_id) 
        DO UPDATE SET quantity = cart_items.quantity + EXCLUDED.quantity, updated_at = NOW()
        RETURNING id, quantity
        "#,
    )
    .bind(auth_user.id)
    .bind(payload.variant_id)
    .bind(payload.quantity)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({
        "success": true,
        "message": "Item added to cart",
        "cart_item_id": item.0,
        "new_quantity": item.1
    })))
}

pub async fn update_cart_item(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateCartItemRequest>,
) -> Result<Json<Value>, AppError> {
    if payload.quantity <= 0 {
        // If 0 or negative, remove the item
        return remove_cart_item(auth_user, State(state), Path(id)).await;
    }

    let result = sqlx::query(
        r#"
        UPDATE cart_items
        SET quantity = $1, updated_at = NOW()
        WHERE id = $2 AND user_id = $3
        "#,
    )
    .bind(payload.quantity)
    .bind(id)
    .bind(auth_user.id)
    .execute(&state.db)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Cart item not found".to_string()));
    }

    Ok(Json(json!({
        "success": true,
        "message": "Cart item updated",
        "quantity": payload.quantity
    })))
}

pub async fn remove_cart_item(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let result = sqlx::query("DELETE FROM cart_items WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(auth_user.id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Cart item not found".to_string()));
    }

    Ok(Json(json!({
        "success": true,
        "message": "Item removed from cart"
    })))
}

pub async fn clear_cart(
    auth_user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    sqlx::query("DELETE FROM cart_items WHERE user_id = $1")
        .bind(auth_user.id)
        .execute(&state.db)
        .await?;

    Ok(Json(json!({
        "success": true,
        "message": "Cart cleared successfully"
    })))
}
