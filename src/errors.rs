use actix_web::HttpResponse;
use serde_json::json;

pub fn bad_request(msg: &str) -> HttpResponse {
    HttpResponse::BadRequest().json(json!({ "error": msg }))
}

pub fn unauthorized(msg: &str) -> HttpResponse {
    HttpResponse::Unauthorized().json(json!({ "error": msg }))
}

pub fn not_found(msg: &str) -> HttpResponse {
    HttpResponse::NotFound().json(json!({ "error": msg }))
}

pub fn server_error(msg: &str) -> HttpResponse {
    HttpResponse::InternalServerError().json(json!({ "error": msg }))
}