//! HTTP/3 server implementation using h3 and quinn
//!
//! This module provides HTTP/3 support for the core-web server.
//! It uses the h3 crate for HTTP/3 protocol handling and quinn for QUIC transport.

use anyhow::Result;
use axum::Router;
use h3::{quic::BidiStream, server::Connection};
use h3_quinn::{quinn::ServerConfig, ConnectionError, Error, OpenStreams};
use quinn::{Endpoint, ServerConfig as QuinnServerConfig};
use rustls::{Certificate, PrivateKey, ServerConfig as RustlsServerConfig};
use rustls_pemfile::{certs, pkcs8_private_keys};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::fs::File;
use tokio::io::AsyncReadExt;

/// Configuration for HTTP/3 server
#[derive(Debug, Clone)]
pub struct Http3Config {
    /// Address to bind the HTTP/3 server to
    pub bind_addr: SocketAddr,
    /// Path to TLS certificate file
    pub cert_path: String,
    /// Path to TLS private key file
    pub key_path: String,
}

/// HTTP/3 server implementation
pub struct Http3Server {
    config: Http3Config,
}

impl Http3Server {
    /// Create a new HTTP/3 server with the given configuration
    pub fn new(config: Http3Config) -> Self {
        Self { config }
    }

    /// Load TLS certificates and private key
    async fn load_certs_and_key(&self) -> Result<(Vec<Certificate>, PrivateKey)> {
        // Load certificate
        let mut cert_file = File::open(&self.config.cert_path).await?;
        let mut cert_data = Vec::new();
        cert_file.read_to_end(&mut cert_data).await?;
        let cert_chain = certs(&mut cert_data.as_slice())?
            .into_iter()
            .map(Certificate)
            .collect();

        // Load private key
        let mut key_file = File::open(&self.config.key_path).await?;
        let mut key_data = Vec::new();
        key_file.read_to_end(&mut key_data).await?;
        let mut keys = pkcs8_private_keys(&mut key_data.as_slice())?;
        
        if keys.is_empty() {
            return Err(anyhow::anyhow!("No private keys found in the key file"));
        }

        Ok((cert_chain, PrivateKey(keys.remove(0))))
    }

    /// Create TLS server configuration
    async fn create_tls_config(&self) -> Result<RustlsServerConfig> {
        let (cert_chain, key) = self.load_certs_and_key().await?;
        
        let mut config = RustlsServerConfig::builder()
            .with_safe_defaults()
            .with_no_client_auth()
            .with_single_cert(cert_chain, key)?;
        
        config.alpn_protocols = vec![b"h3".to_vec()];
        
        Ok(config)
    }

    /// Create QUIC server configuration
    async fn create_quic_config(&self) -> Result<QuinnServerConfig> {
        let tls_config = self.create_tls_config().await?;
        let mut server_config = QuinnServerConfig::with_crypto(Arc::new(tls_config));
        let transport_config = Arc::get_mut(&mut server_config.transport).unwrap();
        transport_config.max_concurrent_uni_streams(0_u8.into());
        
        Ok(server_config)
    }

    /// Start the HTTP/3 server
    pub async fn start(&self, router: Router) -> Result<()> {
        let server_config = self.create_quic_config().await?;
        
        let endpoint = Endpoint::server(server_config, self.config.bind_addr)?;
        
        println!("HTTP/3 server listening on https://{}", self.config.bind_addr);
        
        // Accept incoming connections
        while let Some(conn) = endpoint.accept().await {
            let router = router.clone();
            tokio::spawn(async move {
                if let Err(e) = handle_connection(conn, router).await {
                    eprintln!("Error handling connection: {}", e);
                }
            });
        }
        
        Ok(())
    }
}

/// Handle an incoming HTTP/3 connection
async fn handle_connection(
    conn: quinn::Connecting,
    _router: Router,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let conn = conn.await?;
    let mut h3_conn = h3_quinn::Connection::new(conn);
    
    // Process incoming requests
    loop {
        match h3_conn.accept().await {
            Ok(Some((req, stream))) => {
                tokio::spawn(async move {
                    if let Err(e) = handle_request(req, stream).await {
                        eprintln!("Error handling request: {}", e);
                    }
                });
            }
            Ok(None) => {
                // Connection closed
                break;
            }
            Err(Error::Closed) => {
                // Connection closed
                break;
            }
            Err(e) => {
                eprintln!("Error accepting request: {}", e);
                break;
            }
        }
    }
    
    Ok(())
}

/// Handle an individual HTTP/3 request
async fn handle_request<T>(
    _req: h3::Request<h3::ext::Protocol>,
    _stream: T,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
where
    T: BidiStream<OpenStreams> + Send + Unpin + 'static,
    T::BidiReqStream: Send + Unpin,
    T::BidiResStream: Send + Unpin,
{
    // In a real implementation, we would:
    // 1. Parse the HTTP/3 request
    // 2. Route it through the Axum router
    // 3. Send back the response
    
    // For now, we'll send a simple response
    let response = h3::Response::builder().status(h3::StatusCode::OK).body(())?;
    // stream.send_response(response).await?;
    
    // let body = "Hello from HTTP/3!";
    // stream.send_data(body.into()).await?;
    // stream.finish().await?;
    
    Ok(())
}

/// Generate self-signed certificates for development
pub fn generate_dev_certs() -> Result<(Vec<u8>, Vec<u8>)> {
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()])?;
    let cert_pem = cert.serialize_pem()?;
    let key_pem = cert.serialize_private_key_pem();
    
    Ok((cert_pem.into_bytes(), key_pem.into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn test_http3_config_creation() {
        let config = Http3Config {
            bind_addr: SocketAddr::new(Ipv4Addr::LOCALHOST.into(), 4433),
            cert_path: "cert.pem".to_string(),
            key_path: "key.pem".to_string(),
        };
        
        assert_eq!(config.bind_addr.port(), 4433);
        assert_eq!(config.cert_path, "cert.pem");
        assert_eq!(config.key_path, "key.pem");
    }

    #[tokio::test]
    async fn test_generate_dev_certs() {
        let result = generate_dev_certs();
        assert!(result.is_ok());
        
        let (cert, key) = result.unwrap();
        assert!(!cert.is_empty());
        assert!(!key.is_empty());
    }
}