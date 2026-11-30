use axum::{
    extract::{Path, State},
    Json,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    error::AppError,
    middleware::AuthUser,
    models::{CartItemDetail, CheckoutRequest, Order, OrderDetailResponse, OrderItem},
    routes::auth::AppState,
};

const FREE_SHIPPING_THRESHOLD: f64 = 25.00;
const STANDARD_SHIPPING_FEE: f64 = 4.99;

pub async fn checkout(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CheckoutRequest>,
) -> Result<Json<Value>, AppError> {
    // 1. Fetch current cart items
    let cart_items = sqlx::query_as::<_, CartItemDetail>(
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
        "#,
    )
    .bind(auth_user.id)
    .fetch_all(&state.db)
    .await?;

    if cart_items.is_empty() {
        return Err(AppError::BadRequest("Cannot checkout an empty cart".to_string()));
    }

    // 2. Validate stock
    for item in &cart_items {
        if item.quantity > item.stock_quantity {
            return Err(AppError::BadRequest(format!(
                "Item '{} - {}' has insufficient stock (Requested: {}, Available: {})",
                item.product_title, item.variant_title, item.quantity, item.stock_quantity
            )));
        }
    }

    // 3. Calculate financial totals
    let mut subtotal: f64 = 0.0;
    for item in &cart_items {
        subtotal += item.price * (item.quantity as f64);
    }
    subtotal = (subtotal * 100.0).round() / 100.0;

    let mut discount_amount = 0.0;
    if let Some(ref code) = payload.coupon_code {
        if code.eq_ignore_ascii_case("TEMU10") {
            discount_amount = (subtotal * 0.10 * 100.0).round() / 100.0;
        } else if code.eq_ignore_ascii_case("WELCOME20") {
            discount_amount = (subtotal * 0.20 * 100.0).round() / 100.0;
        }
    }

    let shipping_fee = if subtotal >= FREE_SHIPPING_THRESHOLD {
        0.00
    } else {
        STANDARD_SHIPPING_FEE
    };

    let total_amount = ((subtotal - discount_amount + shipping_fee) * 100.0).round() / 100.0;

    // 4. Begin SQL transaction
    let mut tx = state.db.begin().await?;

    let shipping_json = serde_json::to_value(&payload.shipping_address)
        .map_err(|e| AppError::Internal(format!("Failed to serialize address: {}", e)))?;

    let tracking_number = format!("TEMU-{}", Uuid::new_v4().to_string()[..8].to_uppercase());

    let order = sqlx::query_as::<_, Order>(
        r#"
        INSERT INTO orders (
            user_id, status, subtotal, discount_amount, shipping_fee, total_amount, 
            shipping_address, tracking_number
        )
        VALUES ($1, 'paid', $2, $3, $4, $5, $6, $7)
        RETURNING 
            id, user_id, status,
            subtotal::float8 AS subtotal,
            discount_amount::float8 AS discount_amount,
            shipping_fee::float8 AS shipping_fee,
            total_amount::float8 AS total_amount,
            shipping_address, tracking_number, created_at, updated_at
        "#,
    )
    .bind(auth_user.id)
    .bind(subtotal)
    .bind(discount_amount)
    .bind(shipping_fee)
    .bind(total_amount)
    .bind(&shipping_json)
    .bind(&tracking_number)
    .fetch_one(&mut *tx)
    .await?;

    // 5. Insert order items and deduct inventory
    for item in &cart_items {
        sqlx::query(
            r#"
            INSERT INTO order_items (
                order_id, product_id, variant_id, product_title, variant_title, price, quantity, image_url
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(order.id)
        .bind(item.product_id)
        .bind(item.variant_id)
        .bind(&item.product_title)
        .bind(&item.variant_title)
        .bind(item.price)
        .bind(item.quantity)
        .bind(&item.image_url)
        .execute(&mut *tx)
        .await?;

        // Deduct variant stock
        sqlx::query(
            "UPDATE product_variants SET stock_quantity = stock_quantity - $1 WHERE id = $2",
        )
        .bind(item.quantity)
        .bind(item.variant_id)
        .execute(&mut *tx)
        .await?;

        // Increment product sold_count
        sqlx::query(
            "UPDATE products SET sold_count = sold_count + $1 WHERE id = $2",
        )
        .bind(item.quantity)
        .bind(item.product_id)
        .execute(&mut *tx)
        .await?;
    }

    // 6. Clear user cart
    sqlx::query("DELETE FROM cart_items WHERE user_id = $1")
        .bind(auth_user.id)
        .execute(&mut *tx)
        .await?;

    // 7. Commit transaction
    tx.commit().await?;

    Ok(Json(json!({
        "success": true,
        "message": "Order placed successfully!",
        "order": order
    })))
}

pub async fn list_orders(
    auth_user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let orders = sqlx::query_as::<_, Order>(
        r#"
        SELECT 
            id, user_id, status,
            subtotal::float8 AS subtotal,
            discount_amount::float8 AS discount_amount,
            shipping_fee::float8 AS shipping_fee,
            total_amount::float8 AS total_amount,
            shipping_address, tracking_number, created_at, updated_at
        FROM orders
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(auth_user.id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(json!({
        "success": true,
        "count": orders.len(),
        "orders": orders
    })))
}

pub async fn get_order_detail(
    auth_user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<OrderDetailResponse>, AppError> {
    let order = sqlx::query_as::<_, Order>(
        r#"
        SELECT 
            id, user_id, status,
            subtotal::float8 AS subtotal,
            discount_amount::float8 AS discount_amount,
            shipping_fee::float8 AS shipping_fee,
            total_amount::float8 AS total_amount,
            shipping_address, tracking_number, created_at, updated_at
        FROM orders
        WHERE id = $1 AND user_id = $2
        "#,
    )
    .bind(id)
    .bind(auth_user.id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

    let items = sqlx::query_as::<_, OrderItem>(
        r#"
        SELECT 
            id, order_id, product_id, variant_id, product_title, variant_title,
            price::float8 AS price,
            quantity, image_url
        FROM order_items
        WHERE order_id = $1
        "#,
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(OrderDetailResponse { order, items }))
}
