use actix_web::{web, HttpRequest, HttpResponse};
use mongodb::{Database, bson::doc};

use crate::models::cart::{Cart, CartItem, AddToCartRequest};
use crate::models::product::Product;
use crate::middleware::auth_guard::{verify_token, extract_token};
use crate::errors;

fn get_user_from_req(req: &HttpRequest) -> Option<String> {
    let auth = req.headers().get("Authorization")?.to_str().ok()?;
    let token = extract_token(auth)?;
    let claims = verify_token(token).ok()?;
    Some(claims.user_id)
}

// GET /cart
pub async fn get_cart(
    db: web::Data<Database>,
    req: HttpRequest,
) -> HttpResponse {
    let user_id = match get_user_from_req(&req) {
        Some(id) => id,
        None => return errors::unauthorized("Invalid or missing token"),
    };

    let collection = db.collection::<Cart>("carts");
    match collection.find_one(doc! { "user_id": &user_id }).await {
        Ok(Some(cart)) => HttpResponse::Ok().json(cart),
        Ok(None) => HttpResponse::Ok().json(serde_json::json!({
            "user_id": user_id,
            "items": []
        })),
        Err(_) => errors::server_error("Failed to fetch cart"),
    }
}

// POST /cart/add
pub async fn add_to_cart(
    db: web::Data<Database>,
    req: HttpRequest,
    body: web::Json<AddToCartRequest>,
) -> HttpResponse {
    let user_id = match get_user_from_req(&req) {
        Some(id) => id,
        None => return errors::unauthorized("Invalid or missing token"),
    };

    // Fetch product details
    let products_col = db.collection::<Product>("products");
    let oid = match mongodb::bson::oid::ObjectId::parse_str(&body.product_id) {
        Ok(id) => id,
        Err(_) => return errors::bad_request("Invalid product ID"),
    };

    let product = match products_col.find_one(doc! { "_id": oid }).await {
        Ok(Some(p)) => p,
        _ => return errors::not_found("Product not found"),
    };

    let new_item = CartItem {
        product_id: body.product_id.clone(),
        name: product.name.clone(),
        price: product.price,
        quantity: body.quantity,
    };

    let carts_col = db.collection::<Cart>("carts");
    let existing_cart = carts_col.find_one(doc! { "user_id": &user_id }).await;

    match existing_cart {
        Ok(Some(mut cart)) => {
            // If item exists, update quantity; else add new
            if let Some(item) = cart.items.iter_mut().find(|i| i.product_id == body.product_id) {
                item.quantity += body.quantity;
            } else {
                cart.items.push(new_item);
            }

            let updated_items: Vec<mongodb::bson::Document> = cart.items.iter().map(|i| {
                doc! {
                    "product_id": &i.product_id,
                    "name": &i.name,
                    "price": i.price,
                    "quantity": i.quantity as i32
                }
            }).collect();

            let _ = carts_col.update_one(
                doc! { "user_id": &user_id },
                doc! { "$set": { "items": updated_items } },
            ).await;

            HttpResponse::Ok().json(serde_json::json!({ "message": "Cart updated" }))
        }
        _ => {
            let cart = Cart {
                id: None,
                user_id: user_id.clone(),
                items: vec![new_item],
            };
            match carts_col.insert_one(&cart).await {
                Ok(_) => HttpResponse::Created().json(serde_json::json!({ "message": "Item added to cart" })),
                Err(_) => errors::server_error("Failed to create cart"),
            }
        }
    }
}

// DELETE /cart/remove/{product_id}
pub async fn remove_from_cart(
    db: web::Data<Database>,
    req: HttpRequest,
    path: web::Path<String>,
) -> HttpResponse {
    let user_id = match get_user_from_req(&req) {
        Some(id) => id,
        None => return errors::unauthorized("Invalid or missing token"),
    };

    let product_id = path.into_inner();
    let collection = db.collection::<Cart>("carts");

    let cart = match collection.find_one(doc! { "user_id": &user_id }).await {
        Ok(Some(c)) => c,
        _ => return errors::not_found("Cart not found"),
    };

    let updated_items: Vec<mongodb::bson::Document> = cart.items
        .iter()
        .filter(|i| i.product_id != product_id)
        .map(|i| doc! {
            "product_id": &i.product_id,
            "name": &i.name,
            "price": i.price,
            "quantity": i.quantity as i32
        })
        .collect();

    let _ = collection.update_one(
        doc! { "user_id": &user_id },
        doc! { "$set": { "items": updated_items } },
    ).await;

    HttpResponse::Ok().json(serde_json::json!({ "message": "Item removed from cart" }))
}