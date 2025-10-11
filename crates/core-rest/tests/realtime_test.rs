#[cfg(test)]
mod tests {
    use core_rest::realtime::{WebSocketManager, SSEManager, Message};
    use tokio::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn test_websocket_manager_creation() {
        let manager = WebSocketManager::new();
        assert_eq!(manager.channel_count(), 0);
    }

    #[tokio::test]
    async fn test_websocket_create_channel() {
        let mut manager = WebSocketManager::new();
        let _receiver = manager.create_channel("test_channel".to_string());
        assert_eq!(manager.channel_count(), 1);
        assert!(manager.channel_exists("test_channel"));
    }

    #[tokio::test]
    async fn test_websocket_publish_to_nonexistent_channel() {
        let manager = WebSocketManager::new();
        let message = Message {
            channel: "nonexistent".to_string(),
            content: "test".to_string(),
            timestamp: std::time::SystemTime::now(),
        };
        
        let result = manager.publish(message);
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_websocket_multiple_subscribers() {
        let mut manager = WebSocketManager::new();
        let mut receiver1 = manager.create_channel("test_channel".to_string());
        let mut receiver2 = manager.create_channel("test_channel".to_string());
        
        let message = Message {
            channel: "test_channel".to_string(),
            content: "Hello, World!".to_string(),
            timestamp: std::time::SystemTime::now(),
        };
        
        let result = manager.publish(message);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 2); // Two subscribers
        
        // Check that both receivers got the message
        let received1 = tokio::time::timeout(Duration::from_millis(100), receiver1.recv()).await;
        let received2 = tokio::time::timeout(Duration::from_millis(100), receiver2.recv()).await;
        
        assert!(received1.is_ok());
        assert!(received2.is_ok());
    }

    #[test]
    fn test_sse_manager_creation() {
        let manager = SSEManager::new();
        assert_eq!(manager.client_count(), 0);
    }

    #[tokio::test]
    async fn test_sse_add_client() {
        let mut manager = SSEManager::new();
        let (tx, _rx) = mpsc::unbounded_channel::<String>();
        
        manager.add_client("client1".to_string(), tx);
        assert_eq!(manager.client_count(), 1);
    }

    #[tokio::test]
    async fn test_sse_remove_client() {
        let mut manager = SSEManager::new();
        let (tx, _rx) = mpsc::unbounded_channel::<String>();
        
        manager.add_client("client1".to_string(), tx);
        assert_eq!(manager.client_count(), 1);
        
        manager.remove_client("client1");
        assert_eq!(manager.client_count(), 0);
    }

    #[tokio::test]
    async fn test_sse_broadcast_to_multiple_clients() {
        let mut manager = SSEManager::new();
        let (tx1, mut rx1) = mpsc::unbounded_channel::<String>();
        let (tx2, mut rx2) = mpsc::unbounded_channel::<String>();
        let (tx3, mut rx3) = mpsc::unbounded_channel::<String>();
        
        manager.add_client("client1".to_string(), tx1);
        manager.add_client("client2".to_string(), tx2);
        manager.add_client("client3".to_string(), tx3);
        
        let message = "broadcast message".to_string();
        let sent_count = manager.broadcast(message.clone());
        
        assert_eq!(sent_count, 3);
        
        // Check that all clients received the message
        let msg1 = rx1.recv().await;
        let msg2 = rx2.recv().await;
        let msg3 = rx3.recv().await;
        
        assert_eq!(msg1.unwrap(), message);
        assert_eq!(msg2.unwrap(), message);
        assert_eq!(msg3.unwrap(), message);
    }

    #[tokio::test]
    async fn test_sse_broadcast_with_disconnected_client() {
        let mut manager = SSEManager::new();
        let (tx1, mut rx1) = mpsc::unbounded_channel::<String>();
        let (tx2, _rx2) = mpsc::unbounded_channel::<String>();
        
        manager.add_client("client1".to_string(), tx1);
        manager.add_client("client2".to_string(), tx2);
        
        // Drop one receiver to simulate disconnection
        drop(_rx2);
        
        let message = "test message".to_string();
        let sent_count = manager.broadcast(message.clone());
        
        // Only one client should receive the message successfully
        assert_eq!(sent_count, 1);
        
        let msg1 = rx1.recv().await;
        assert_eq!(msg1.unwrap(), message);
    }
}