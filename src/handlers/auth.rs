use actix_web::{web, HttpResponse};
use mongodb::{Database, bson::doc};
use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{encode, EncodingKey, Header};
use chrono::Utc;
use std::env;

use crate::models::user::{User, RegisterRequest, LoginRequest};
use crate::middleware::auth_guard::Claims;
use crate::errors;

// POST /register
pub async fn register(
    db: web::Data<Database>,
    body: web::Json<RegisterRequest>,
) -> HttpResponse {
    let collection = db.collection::<User>("users");

    // Check if email already exists
    let existing = collection.find_one(doc! { "email": &body.email }).await;
    if let Ok(Some(_)) = existing {
        return errors::bad_request("Email already registered");
    }

    let password_hash = match hash(&body.password, DEFAULT_COST) {
        Ok(h) => h,
        Err(_) => return errors::server_error("Failed to hash password"),
    };

    let user = User {
        id: None,
        name: body.name.clone(),
        email: body.email.clone(),
        password_hash,
        created_at: Utc::now(),
    };

    match collection.insert_one(&user).await {
        Ok(_) => HttpResponse::Created().json(serde_json::json!({
            "message": "User registered successfully"
        })),
        Err(_) => errors::server_error("Failed to register user"),
    }
}

// POST /login
pub async fn login(
    db: web::Data<Database>,
    body: web::Json<LoginRequest>,
) -> HttpResponse {
    let collection = db.collection::<User>("users");

    let user = match collection.find_one(doc! { "email": &body.email }).await {
        Ok(Some(u)) => u,
        _ => return errors::unauthorized("Invalid email or password"),
    };

    let valid = verify(&body.password, &user.password_hash).unwrap_or(false);
    if !valid {
        return errors::unauthorized("Invalid email or password");
    }

    let user_id = user.id.unwrap().to_hex();
    let expiry = Utc::now().timestamp() as usize + 86400; // 24 hours

    let claims = Claims {
        user_id: user_id.clone(),
        email: user.email.clone(),
        exp: expiry,
    };

    let secret = env::var("JWT_SECRET").expect("JWT_SECRET not set");
    let token = match encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    ) {
        Ok(t) => t,
        Err(_) => return errors::server_error("Failed to generate token"),
    };

    HttpResponse::Ok().json(serde_json::json!({
        "token": token,
        "user": {
            "id": user_id,
            "name": user.name,
            "email": user.email
        }
    }))
}