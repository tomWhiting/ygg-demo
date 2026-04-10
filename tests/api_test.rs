use ygg_demo::config::Config;
use ygg_demo::api::Server;

#[test]
fn health_returns_ok() {
    let config = Config {
        host: "localhost".to_string(),
        port: 3000,
        database_url: "postgres://localhost/test".to_string(),
    };
    let server = Server::new(config);
    assert!(server.health().starts_with("OK"));
}

#[test]
fn status_includes_host_and_port() {
    let config = Config {
        host: "0.0.0.0".to_string(),
        port: 8080,
        database_url: "sqlite://data.db".to_string(),
    };
    let server = Server::new(config);
    let status = server.status();
    assert!(status.contains("host=0.0.0.0"));
    assert!(status.contains("port=8080"));
}

#[test]
fn bind_addr_format() {
    let config = Config {
        host: "127.0.0.1".to_string(),
        port: 9090,
        database_url: "test".to_string(),
    };
    assert_eq!(config.bind_addr(), "127.0.0.1:9090");
}
