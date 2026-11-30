use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CartItem {
    pub id: Uuid,
    pub user_id: Uuid,
    pub variant_id: Uuid,
    pub quantity: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CartItemDetail {
    pub id: Uuid,
    pub user_id: Uuid,
    pub variant_id: Uuid,
    pub quantity: i32,
    pub product_id: Uuid,
    pub product_title: String,
    pub variant_title: String,
    pub sku: String,
    pub price: f64,
    pub stock_quantity: i32,
    pub image_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddToCartRequest {
    pub variant_id: Uuid,
    pub quantity: i32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCartItemRequest {
    pub quantity: i32,
}

#[derive(Debug, Serialize)]
pub struct CartSummary {
    pub items: Vec<CartItemDetail>,
    pub total_items: i32,
    pub subtotal: f64,
    pub free_shipping_threshold: f64,
    pub amount_for_free_shipping: f64,
    pub qualifies_for_free_shipping: bool,
}
