use mongodb::{Client, Database};
use std::env;

pub async fn connect_db() -> Result<Database, mongodb::error::Error> {
    let uri = env::var("MONGODB_URI").expect("MONGODB_URI not set in .env");
    let db_name = env::var("MONGODB_DB").expect("MONGODB_DB not set in .env");

    let client = Client::with_uri_str(&uri).await?;
    let db = client.database(&db_name);

    println!("✅ Connected to MongoDB: {}", db_name);
    Ok(db)
}