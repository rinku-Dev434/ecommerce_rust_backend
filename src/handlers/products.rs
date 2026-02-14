use actix_web::{web, HttpRequest, HttpResponse};
use mongodb::{Database, bson::doc};
use futures::TryStreamExt;

use crate::models::product::Product;
use crate::middleware::auth_guard::{verify_token, extract_token};
use crate::errors;

fn get_user_from_req(req: &HttpRequest) -> Option<String> {
    let auth = req.headers().get("Authorization")?.to_str().ok()?;
    let token = extract_token(auth)?;
    let claims = verify_token(token).ok()?;
    Some(claims.user_id)
}

// GET /products
pub async fn get_products(
    db: web::Data<Database>,
    req: HttpRequest,
) -> HttpResponse {
    if get_user_from_req(&req).is_none() {
        return errors::unauthorized("Invalid or missing token");
    }

    let collection = db.collection::<Product>("products");
    let mut cursor = match collection.find(doc! {}).await {
        Ok(c) => c,
        Err(_) => return errors::server_error("Failed to fetch products"),
    };

    let mut products = vec![];
    while let Ok(Some(p)) = cursor.try_next().await {
        products.push(p);
    }

    HttpResponse::Ok().json(products)
}

// GET /products/search?q=
pub async fn search_products(
    db: web::Data<Database>,
    req: HttpRequest,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> HttpResponse {
    if get_user_from_req(&req).is_none() {
        return errors::unauthorized("Invalid or missing token");
    }

    let q = match query.get("q") {
        Some(v) => v.clone(),
        None => return errors::bad_request("Query parameter 'q' is required"),
    };

    let collection = db.collection::<Product>("products");
    let filter = doc! { "name": { "$regex": &q, "$options": "i" } };

    let mut cursor = match collection.find(filter).await {
        Ok(c) => c,
        Err(_) => return errors::server_error("Search failed"),
    };

    let mut products = vec![];
    while let Ok(Some(p)) = cursor.try_next().await {
        products.push(p);
    }

    HttpResponse::Ok().json(products)
}