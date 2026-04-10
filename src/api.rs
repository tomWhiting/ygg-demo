use crate::config::Config;

/// API server handler.
pub struct Server {
    config: Config,
}

impl Server {
    /// Creates a new server with the given configuration.
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// Returns the bind address for this server.
    pub fn addr(&self) -> String {
        self.config.bind_addr()
    }

    /// Handles a health check request.
    pub fn health(&self) -> String {
        format!("OK — listening on {}", self.addr())
    }

    /// Handles a status request.
    pub fn status(&self) -> String {
        format!(
            "host={} port={} db={}",
            self.config.host, self.config.port, self.config.database_url
        )
    }
}
