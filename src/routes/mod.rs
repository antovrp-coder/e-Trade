pub mod auth;
pub mod cart;
pub mod orders;
pub mod products;

use axum::{
    routing::{delete, get, post, put},
    Router,
};

pub use auth::AppState;

pub fn create_router(state: AppState) -> Router {
    let auth_routes = Router::new()
        .route("/register", post(auth::register))
        .route("/login", post(auth::login))
        .route("/me", get(auth::me));

    let product_routes = Router::new()
        .route("/", get(products::list_products))
        .route("/flash-deals", get(products::get_flash_deals))
        .route("/{id}", get(products::get_product_detail));

    let category_routes = Router::new()
        .route("/", get(products::list_categories));

    let cart_routes = Router::new()
        .route("/", get(cart::get_cart))
        .route("/items", post(cart::add_to_cart))
        .route("/items/{id}", put(cart::update_cart_item))
        .route("/items/{id}", delete(cart::remove_cart_item))
        .route("/clear", delete(cart::clear_cart));

    let order_routes = Router::new()
        .route("/checkout", post(orders::checkout))
        .route("/", get(orders::list_orders))
        .route("/{id}", get(orders::get_order_detail));

    Router::new()
        .nest("/api/auth", auth_routes)
        .nest("/api/products", product_routes)
        .nest("/api/categories", category_routes)
        .nest("/api/cart", cart_routes)
        .nest("/api/orders", order_routes)
        .with_state(state)
}
