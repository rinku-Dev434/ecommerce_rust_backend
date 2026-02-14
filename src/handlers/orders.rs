use actix_web::{web, HttpRequest, HttpResponse};
use mongodb::{Database, bson::doc};

use crate::models::order::Order;
use crate::middleware::auth_guard::{verify_token, extract_token};
use crate::errors;

fn get_user_from_req(req: &HttpRequest) -> Option<String> {
    let auth = req.headers().get("Authorization")?.to_str().ok()?;
    let token = extract_token(auth)?;
    let claims = verify_token(token).ok()?;
    Some(claims.user_id)
}

// GET /order/{id}
pub async fn get_order(
    db: web::Data<Database>,
    req: HttpRequest,
    path: web::Path<String>,
) -> HttpResponse {
    let user_id = match get_user_from_req(&req) {
        Some(id) => id,
        None => return errors::unauthorized("Invalid or missing token"),
    };

    let order_id = path.into_inner();
    let oid = match mongodb::bson::oid::ObjectId::parse_str(&order_id) {
        Ok(id) => id,
        Err(_) => return errors::bad_request("Invalid order ID"),
    };

    let collection = db.collection::<Order>("orders");
    match collection.find_one(doc! { "_id": oid, "user_id": &user_id }).await {
        Ok(Some(order)) => HttpResponse::Ok().json(serde_json::json!({
            "order_id": order_id,
            "status": order.status,
            "items": order.items,
            "delivery_to": {
                "address": order.location.address,
                "city": order.location.city,
                "pincode": order.location.pincode
            },
            "total_price": order.total_price,
            "upi_ref": order.upi_ref,
            "ordered_at": order.created_at
        })),
        Ok(None) => errors::not_found("Order not found"),
        Err(_) => errors::server_error("Failed to fetch order"),
    }
}