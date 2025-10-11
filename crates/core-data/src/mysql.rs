use sqlx::{MySqlPool, mysql::MySqlPoolOptions};
use uuid::Uuid;
use crate::models::user::{User, CreateUserRequest, UpdateUserRequest};
use chrono::Utc;

pub async fn make_pool(url: &str) -> sqlx::Result<MySqlPool> {
    MySqlPoolOptions::new()
        .max_connections(10)
        .connect(url)
        .await
}

#[derive(Clone, Debug)]
pub struct UserRepository {
    pool: MySqlPool,
}

impl UserRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, request: CreateUserRequest) -> sqlx::Result<User> {
        let id = Uuid::new_v4();
        let now = Utc::now();
        
        sqlx::query(
            "INSERT INTO users (id, name, email, created_at) VALUES (?, ?, ?, ?)"
        )
        .bind(id.to_string())
        .bind(&request.name)
        .bind(&request.email)
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(User {
            id,
            name: request.name,
            email: request.email,
            created_at: now,
        })
    }

    pub async fn find_all(&self) -> sqlx::Result<Vec<User>> {
        sqlx::query_as::<_, User>("SELECT id, name, email, created_at FROM users")
            .fetch_all(&self.pool)
            .await
    }

    pub async fn find_by_id(&self, id: Uuid) -> sqlx::Result<Option<User>> {
        match sqlx::query_as::<_, User>("SELECT id, name, email, created_at FROM users WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
        {
            Ok(user) => Ok(user),
            Err(e) => Err(e),
        }
    }

    pub async fn update(&self, id: Uuid, request: UpdateUserRequest) -> sqlx::Result<Option<User>> {
        // First check if user exists
        if let Some(_) = self.find_by_id(id).await? {
            // Update the user
            let mut query = "UPDATE users SET ".to_string();
            let mut params: Vec<String> = vec![];
            
            if let Some(name) = request.name {
                query.push_str("name = ?, ");
                params.push(name);
            }
            
            if let Some(email) = request.email {
                query.push_str("email = ?, ");
                params.push(email);
            }
            
            // Remove trailing comma and space
            if query.ends_with(", ") {
                query.truncate(query.len() - 2);
            }
            
            query.push_str(" WHERE id = ?");
            params.push(id.to_string());
            
            // Execute update
            sqlx::query(&query)
                .bind(params[0].clone())
                .bind(params[1].clone())
                .bind(params[2].clone())
                .execute(&self.pool)
                .await?;
            
            // Return updated user
            self.find_by_id(id).await
        } else {
            Ok(None)
        }
    }

    pub async fn delete(&self, id: Uuid) -> sqlx::Result<bool> {
        let result = sqlx::query("DELETE FROM users WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
            
        Ok(result.rows_affected() > 0)
    }
}