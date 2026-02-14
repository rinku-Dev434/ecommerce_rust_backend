use actix_web::{web, HttpRequest, HttpResponse};
use mongodb::{Database, bson::doc};
use chrono::Utc;
use uuid::Uuid;

use crate::models::cart::Cart;
use crate::models::location::Location;
use crate::models::order::{Order, UpiPaymentRequest};
use crate::middleware::auth_guard::{verify_token, extract_token};
use crate::errors;

const DELIVERY_FEE: f64 = 40.0;

fn get_user_from_req(req: &HttpRequest) -> Option<String> {
    let auth = req.headers().get("Authorization")?.to_str().ok()?;
    let token = extract_token(auth)?;
    let claims = verify_token(token).ok()?;
    Some(claims.user_id)
}

// POST /pay
pub async fn pay_upi(
    db: web::Data<Database>,
    req: HttpRequest,
    body: web::Json<UpiPaymentRequest>,
) -> HttpResponse {
    let user_id = match get_user_from_req(&req) {
        Some(id) => id,
        None => return errors::unauthorized("Invalid or missing token"),
    };

    // Validate UPI ID format (basic check)
    if !body.upi_id.contains('@') {
        return errors::bad_request("Invalid UPI ID format. Example: name@upi");
    }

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

    // Generate UPI reference number
    let upi_ref = format!("UPI{}", &Uuid::new_v4().to_string().replace("-", "")[..12].to_uppercase());

    // Create order
    let order = Order {
        id: None,
        user_id: user_id.clone(),
        items: cart.items.clone(),
        location: location.clone(),
        total_price: total,
        upi_ref: upi_ref.clone(),
        status: "confirmed".to_string(),
        created_at: Utc::now(),
    };

    let orders_col = db.collection::<Order>("orders");
    let inserted = match orders_col.insert_one(&order).await {
        Ok(r) => r,
        Err(_) => return errors::server_error("Failed to place order"),
    };

    // Clear cart after payment
    let _ = cart_col.delete_one(doc! { "user_id": &user_id }).await;

    let order_id = inserted.inserted_id.as_object_id().unwrap().to_hex();

    HttpResponse::Ok().json(serde_json::json!({
        "message": "Payment successful",
        "order_id": order_id,
        "upi_ref": upi_ref,
        "total_paid": total,
        "status": "confirmed"
    }))
}