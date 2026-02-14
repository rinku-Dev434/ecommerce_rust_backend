use actix_web::{web, HttpRequest, HttpResponse};
use mongodb::{Database, bson::doc};

use crate::models::location::{Location, LocationRequest};
use crate::middleware::auth_guard::{verify_token, extract_token};
use crate::errors;

fn get_user_from_req(req: &HttpRequest) -> Option<String> {
    let auth = req.headers().get("Authorization")?.to_str().ok()?;
    let token = extract_token(auth)?;
    let claims = verify_token(token).ok()?;
    Some(claims.user_id)
}

// POST /location
pub async fn add_location(
    db: web::Data<Database>,
    req: HttpRequest,
    body: web::Json<LocationRequest>,
) -> HttpResponse {
    let user_id = match get_user_from_req(&req) {
        Some(id) => id,
        None => return errors::unauthorized("Invalid or missing token"),
    };

    let collection = db.collection::<Location>("locations");

    let location = Location {
        id: None,
        user_id: user_id.clone(),
        address: body.address.clone(),
        city: body.city.clone(),
        pincode: body.pincode.clone(),
    };

    // Replace existing location or insert new
    let existing = collection.find_one(doc! { "user_id": &user_id }).await;

    match existing {
        Ok(Some(_)) => {
            let _ = collection.update_one(
                doc! { "user_id": &user_id },
                doc! { "$set": {
                    "address": &body.address,
                    "city": &body.city,
                    "pincode": &body.pincode
                }},
            ).await;
            HttpResponse::Ok().json(serde_json::json!({ "message": "Location updated" }))
        }
        _ => {
            match collection.insert_one(&location).await {
                Ok(_) => HttpResponse::Created().json(serde_json::json!({ "message": "Location saved" })),
                Err(_) => errors::server_error("Failed to save location"),
            }
        }
    }
}