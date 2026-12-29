//! The one place the app opens a network connection.

use std::io::Read;
use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig};

use crate::error::{Error, ErrorCode, Result};

/// A file being received.
pub struct Response {
    /// The size the server announced, if it did. It is only a hint: the reader applies its own limit.
    pub length: Option<u64>,
    pub body: Box<dyn Read + Send>,
}

/// How the core asks a repository for a file. Tests use a stand-in, so they never touch the network.
pub trait Fetch: Send + Sync {
    fn get(&self, url: &str) -> Result<Response>;
}

const CONNECT: Duration = Duration::from_secs(15);
const ANSWER: Duration = Duration::from_secs(30);
/// For the whole body, so a connection that stops sending does not hang for ever.
const BODY: Duration = Duration::from_mins(30);

/// HTTPS only, redirects included, verified with the system's certificate store.
pub struct HttpFetch {
    agent: ureq::Agent,
}

impl HttpFetch {
    #[must_use]
    pub fn new() -> HttpFetch {
        // rustls asks the process for its cryptography. An error means it was already chosen.
        // an error means a provider is already installed
        drop(rustls::crypto::aws_lc_rs::default_provider().install_default());
        let tls = TlsConfig::builder()
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = ureq::Agent::config_builder()
            .https_only(true)
            .tls_config(tls)
            .timeout_connect(Some(CONNECT))
            .timeout_recv_response(Some(ANSWER))
            .timeout_recv_body(Some(BODY))
            .user_agent("ma.a.lah")
            // Requests are rare and far apart. A kept connection that the server has closed in the
            // meantime would fail the next one.
            .max_idle_connections(0)
            .build();
        HttpFetch {
            agent: config.into(),
        }
    }
}

impl Default for HttpFetch {
    fn default() -> HttpFetch {
        HttpFetch::new()
    }
}

impl Fetch for HttpFetch {
    fn get(&self, url: &str) -> Result<Response> {
        let response = self.agent.get(url).call().map_err(|e| {
            Error::new(
                ErrorCode::RepositoryUnreachable,
                format!("The repository cannot be reached: {e}."),
            )
        })?;
        let body = response.into_body();
        Ok(Response {
            length: body.content_length(),
            body: Box::new(body.into_reader()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_addresses_are_refused_without_a_connection() {
        for url in ["http://127.0.0.1:9/x", "ftp://127.0.0.1/x"] {
            let e = HttpFetch::new().get(url).err().expect("refused");
            assert_eq!(e.code, ErrorCode::RepositoryUnreachable);
        }
    }
}
