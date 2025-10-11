use tokio::sync::broadcast;
use tokio::time;

#[derive(Debug, Clone)]
pub struct Message {
    pub channel: String,
    pub content: String,
    pub timestamp: std::time::SystemTime,
}

pub struct WebSocketManager {
    channels: std::collections::HashMap<String, broadcast::Sender<Message>>,
}

impl WebSocketManager {
    pub fn new() -> Self {
        Self {
            channels: std::collections::HashMap::new(),
        }
    }

    pub fn create_channel(&mut self, name: String) -> broadcast::Receiver<Message> {
        if !self.channels.contains_key(&name) {
            let (tx, _) = broadcast::channel(100);
            self.channels.insert(name.clone(), tx);
        }
        
        self.channels.get(&name).unwrap().subscribe()
    }

    pub fn publish(&self, message: Message) -> Result<usize, broadcast::error::SendError<Message>> {
        if let Some(tx) = self.channels.get(&message.channel) {
            tx.send(message)
        } else {
            Err(broadcast::error::SendError(message))
        }
    }

    pub fn channel_exists(&self, name: &str) -> bool {
        self.channels.contains_key(name)
    }

    pub fn channel_count(&self) -> usize {
        self.channels.len()
    }
}

pub struct SSEManager {
    clients: std::collections::HashMap<String, tokio::sync::mpsc::UnboundedSender<String>>,
}

impl SSEManager {
    pub fn new() -> Self {
        Self {
            clients: std::collections::HashMap::new(),
        }
    }

    pub fn add_client(&mut self, id: String, sender: tokio::sync::mpsc::UnboundedSender<String>) {
        self.clients.insert(id, sender);
    }

    pub fn remove_client(&mut self, id: &str) {
        self.clients.remove(id);
    }

    pub fn broadcast(&self, data: String) -> usize {
        let mut sent_count = 0;
        for (_, sender) in self.clients.iter() {
            if sender.send(data.clone()).is_ok() {
                sent_count += 1;
            }
        }
        sent_count
    }

    pub fn client_count(&self) -> usize {
        self.clients.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc;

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
    async fn test_websocket_publish_message() {
        let mut manager = WebSocketManager::new();
        let mut receiver = manager.create_channel("test_channel".to_string());
        
        let message = Message {
            channel: "test_channel".to_string(),
            content: "Hello, World!".to_string(),
            timestamp: std::time::SystemTime::now(),
        };
        
        let result = manager.publish(message.clone());
        assert!(result.is_ok());
        
        // Check that the message was received
        let received = time::timeout(std::time::Duration::from_millis(100), receiver.recv()).await;
        assert!(received.is_ok());
        assert_eq!(received.unwrap().unwrap().content, "Hello, World!");
    }

    #[test]
    fn test_sse_manager_creation() {
        let manager = SSEManager::new();
        assert_eq!(manager.client_count(), 0);
    }

    #[tokio::test]
    async fn test_sse_add_remove_client() {
        let mut manager = SSEManager::new();
        let (tx, _rx) = mpsc::unbounded_channel::<String>();
        
        manager.add_client("client1".to_string(), tx);
        assert_eq!(manager.client_count(), 1);
        
        manager.remove_client("client1");
        assert_eq!(manager.client_count(), 0);
    }

    #[tokio::test]
    async fn test_sse_broadcast() {
        let mut manager = SSEManager::new();
        let (tx1, mut rx1) = mpsc::unbounded_channel::<String>();
        let (tx2, mut rx2) = mpsc::unbounded_channel::<String>();
        
        manager.add_client("client1".to_string(), tx1);
        manager.add_client("client2".to_string(), tx2);
        
        let sent_count = manager.broadcast("test message".to_string());
        assert_eq!(sent_count, 2);
        
        // Check that both clients received the message
        let msg1 = rx1.recv().await;
        let msg2 = rx2.recv().await;
        
        assert!(msg1.is_some());
        assert_eq!(msg1.unwrap(), "test message");
        assert!(msg2.is_some());
        assert_eq!(msg2.unwrap(), "test message");
    }
}