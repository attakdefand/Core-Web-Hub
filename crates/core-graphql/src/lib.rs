use async_graphql::{Object, Schema, EmptyMutation, EmptySubscription, SimpleObject};
use core_data::models::user::User;

#[derive(SimpleObject)]
pub struct HealthStatus {
    pub status: String,
    pub message: String,
}

pub struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn ping(&self) -> &'static str {
        "pong"
    }
    
    async fn health(&self) -> HealthStatus {
        HealthStatus {
            status: "healthy".to_string(),
            message: "Service is running".to_string(),
        }
    }
}

pub type CoreSchema = Schema<QueryRoot, EmptyMutation, EmptySubscription>;

pub fn create_schema() -> CoreSchema {
    Schema::build(QueryRoot, EmptyMutation, EmptySubscription).finish()
}