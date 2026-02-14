use serde::{Deserialize, Serialize};
use mongodb::bson::oid::ObjectId;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Location {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub user_id: String,
    pub address: String,
    pub city: String,
    pub pincode: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LocationRequest {
    pub address: String,
    pub city: String,
    pub pincode: String,
}