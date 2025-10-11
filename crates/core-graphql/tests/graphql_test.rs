#[cfg(test)]
mod tests {
    use core_graphql::{QueryRoot, schema};
    use async_graphql::{Schema, EmptyMutation, EmptySubscription};

    #[test]
    fn test_graphql_schema_creation() {
        let schema = schema();
        assert!(true); // If we get here, the schema was created successfully
    }

    #[tokio::test]
    async fn test_graphql_ping_query() {
        let schema = schema();
        let query = "{ ping }";
        let res = schema.execute(query).await;
        assert_eq!(res.data.to_string(), "pong");
    }
}