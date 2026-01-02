use crate::error::{IndexerError, Result};

pub struct IpfsResolver {
    gateway_url: String,
}

impl IpfsResolver {
    pub fn new(gateway_url: String) -> Self {
        Self { gateway_url }
    }

    pub fn resolve_uri(&self, uri: &str) -> Result<String> {
        if uri.is_empty() {
            return Err(IndexerError::InvalidUri("Empty URI".to_string()));
        }

        if uri.starts_with("ipfs://") {
            let hash = uri.trim_start_matches("ipfs://");
            let hash = hash.trim_start_matches("ipfs/");

            let gateway = self.gateway_url.trim_end_matches('/');
            return Ok(format!("{}/{}", gateway, hash));
        }

        if uri.starts_with("http://") || uri.starts_with("https://") {
            return Ok(uri.to_string());
        }

        if uri.starts_with("data:") {
            return Ok(uri.to_string());
        }

        if uri.starts_with("ar://") {
            let hash = uri.trim_start_matches("ar://");
            return Ok(format!("https://arweave.net/{}", hash));
        }

        if uri.starts_with("Qm") || uri.starts_with("ba") {
            let gateway = self.gateway_url.trim_end_matches('/');
            return Ok(format!("{}/{}", gateway, uri));
        }

        Err(IndexerError::InvalidUri(format!(
            "Unsupported URI scheme: {}",
            uri
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ipfs_uri_resolution() {
        let resolver = IpfsResolver::new("https://ipfs.io/ipfs/".to_string());

        assert_eq!(
            resolver.resolve_uri("ipfs://QmTest123").unwrap(),
            "https://ipfs.io/ipfs/QmTest123"
        );

        assert_eq!(
            resolver.resolve_uri("ipfs://ipfs/QmTest123").unwrap(),
            "https://ipfs.io/ipfs/QmTest123"
        );

        assert_eq!(
            resolver
                .resolve_uri("https://example.com/metadata.json")
                .unwrap(),
            "https://example.com/metadata.json"
        );

        assert_eq!(
            resolver.resolve_uri("QmTest123").unwrap(),
            "https://ipfs.io/ipfs/QmTest123"
        );
    }

    #[test]
    fn test_http_and_https_uris() {
        let resolver = IpfsResolver::new("https://ipfs.io/ipfs/".to_string());

        assert_eq!(
            resolver.resolve_uri("http://example.com/token/1").unwrap(),
            "http://example.com/token/1"
        );

        assert_eq!(
            resolver
                .resolve_uri("https://api.example.com/metadata.json")
                .unwrap(),
            "https://api.example.com/metadata.json"
        );
    }

    #[test]
    fn test_data_uri() {
        let resolver = IpfsResolver::new("https://ipfs.io/ipfs/".to_string());

        let data_uri = "data:application/json;base64,eyJuYW1lIjoiVGVzdCJ9";
        assert_eq!(resolver.resolve_uri(data_uri).unwrap(), data_uri);
    }

    #[test]
    fn test_arweave_uri() {
        let resolver = IpfsResolver::new("https://ipfs.io/ipfs/".to_string());

        assert_eq!(
            resolver.resolve_uri("ar://ArweaveHash123").unwrap(),
            "https://arweave.net/ArweaveHash123"
        );
    }

    #[test]
    fn test_bare_ipfs_hash() {
        let resolver = IpfsResolver::new("https://ipfs.io/ipfs/".to_string());

        // CIDv0 starting with Qm
        assert_eq!(
            resolver
                .resolve_uri("QmYwAPJzv5CZsnA625s3Xf2nemtYgPpHdWEz79ojWnPbdG")
                .unwrap(),
            "https://ipfs.io/ipfs/QmYwAPJzv5CZsnA625s3Xf2nemtYgPpHdWEz79ojWnPbdG"
        );

        // CIDv1 starting with ba
        assert_eq!(
            resolver
                .resolve_uri("bafybeigdyrzt5sfp7udm7hu76uh7y26nf3efuylqabf3oclgtqy55fbzdi")
                .unwrap(),
            "https://ipfs.io/ipfs/bafybeigdyrzt5sfp7udm7hu76uh7y26nf3efuylqabf3oclgtqy55fbzdi"
        );
    }

    #[test]
    fn test_gateway_with_trailing_slash() {
        let resolver = IpfsResolver::new("https://ipfs.io/ipfs/".to_string());
        assert_eq!(
            resolver.resolve_uri("ipfs://QmTest").unwrap(),
            "https://ipfs.io/ipfs/QmTest"
        );
    }

    #[test]
    fn test_gateway_without_trailing_slash() {
        let resolver = IpfsResolver::new("https://ipfs.io/ipfs".to_string());
        assert_eq!(
            resolver.resolve_uri("ipfs://QmTest").unwrap(),
            "https://ipfs.io/ipfs/QmTest"
        );
    }

    #[test]
    fn test_empty_uri_returns_error() {
        let resolver = IpfsResolver::new("https://ipfs.io/ipfs/".to_string());
        assert!(resolver.resolve_uri("").is_err());
    }

    #[test]
    fn test_unsupported_scheme_returns_error() {
        let resolver = IpfsResolver::new("https://ipfs.io/ipfs/".to_string());
        assert!(resolver.resolve_uri("ftp://example.com/file").is_err());
        assert!(resolver.resolve_uri("magnet:?xt=urn:btih:123").is_err());
    }

    #[test]
    fn test_custom_gateway() {
        let resolver = IpfsResolver::new("https://cloudflare-ipfs.com/ipfs/".to_string());
        assert_eq!(
            resolver.resolve_uri("ipfs://QmTest").unwrap(),
            "https://cloudflare-ipfs.com/ipfs/QmTest"
        );
    }
}
