use actix_web::{web, HttpRequest, HttpResponse};
use mongodb::{Database, bson::doc};

use crate::models::cart::Cart;
use crate::models::location::Location;
use crate::middleware::auth_guard::{verify_token, extract_token};
use crate::errors;

const DELIVERY_FEE: f64 = 40.0;

fn get_user_from_req(req: &HttpRequest) -> Option<String> {
    let auth = req.headers().get("Authorization")?.to_str().ok()?;
    let token = extract_token(auth)?;
    let claims = verify_token(token).ok()?;
    Some(claims.user_id)
}

// GET /checkout
pub async fn get_total(
    db: web::Data<Database>,
    req: HttpRequest,
) -> HttpResponse {
    let user_id = match get_user_from_req(&req) {
        Some(id) => id,
        None => return errors::unauthorized("Invalid or missing token"),
    };

    // Get cart
    let cart_col = db.collection::<Cart>("carts");
    let cart = match cart_col.find_one(doc! { "user_id": &user_id }).await {
        Ok(Some(c)) => c,
        _ => return errors::not_found("Cart is empty"),
    };

    if cart.items.is_empty() {
        return errors::bad_request("Cart is empty");
    }

    // Get location
    let loc_col = db.collection::<Location>("locations");
    let location = match loc_col.find_one(doc! { "user_id": &user_id }).await {
        Ok(Some(l)) => l,
        _ => return errors::not_found("Delivery location not set"),
    };

    let subtotal: f64 = cart.items.iter().map(|i| i.price * i.quantity as f64).sum();
    let total = subtotal + DELIVERY_FEE;

    HttpResponse::Ok().json(serde_json::json!({
        "items": cart.items,
        "subtotal": subtotal,
        "delivery_fee": DELIVERY_FEE,
        "total": total,
        "delivery_to": {
            "address": location.address,
            "city": location.city,
            "pincode": location.pincode
        }
    }))
}