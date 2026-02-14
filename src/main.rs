mod config;
mod errors;
mod middleware;
mod models;
mod handlers;

use actix_web::{web, App, HttpServer, HttpResponse};
use dotenv::dotenv;
use std::env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let db = config::connect_db().await.expect("Failed to connect to MongoDB");
    let db_data = web::Data::new(db);

    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let port: u16 = port.parse().expect("PORT must be a number");

    println!("🚀 Server running at http://localhost:{}", port);

    HttpServer::new(move || {
        App::new()
            .app_data(db_data.clone())

            // ✅ Home Route (ONLY ADDITION)
            .route("/", web::get().to(|| async {
                HttpResponse::Ok().body("Server is working 🚀")
            }))

            // Auth
            .route("/register", web::post().to(handlers::auth::register))
            .route("/login", web::post().to(handlers::auth::login))

            // Products
            .route("/products", web::get().to(handlers::products::get_products))
            .route("/products/search", web::get().to(handlers::products::search_products))

            // Cart
            .route("/cart", web::get().to(handlers::cart::get_cart))
            .route("/cart/add", web::post().to(handlers::cart::add_to_cart))
            .route("/cart/remove/{product_id}", web::delete().to(handlers::cart::remove_from_cart))

            // Location
            .route("/location", web::post().to(handlers::location::add_location))

            // Checkout
            .route("/checkout", web::get().to(handlers::checkout::get_total))

            // Payment
            .route("/pay", web::post().to(handlers::payment::pay_upi))

            // Orders
            .route("/order/{id}", web::get().to(handlers::orders::get_order))
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
