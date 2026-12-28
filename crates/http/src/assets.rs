use crate::routes::ApiError;
use axum::{
    body::Body,
    extract::Request,
    response::{IntoResponse, Response},
};
use bytes::Bytes;
use http::{header, HeaderValue, Method, StatusCode};
use sha2::{Digest, Sha256};
use share_domain::{Error, RelativePath};
use share_storage::{WebAsset, MAX_ASSET_BYTES, MAX_ASSET_FILES};
use std::{collections::HashMap, sync::Arc};
mod compression;
mod encoding;

struct Representation {
    bytes: Bytes,
    etag: HeaderValue,
}

impl Representation {
    fn new(bytes: Bytes) -> Self {
        let digest = Sha256::digest(&bytes);
        let etag = format!("\"{digest:x}\"")
            .parse()
            .expect("generated ASCII validator");
        Self { bytes, etag }
    }
}

struct Asset {
    original: Representation,
    gzip: Option<Representation>,
    content_type: HeaderValue,
}

struct Bundle {
    assets: HashMap<String, Asset>,
    original_bytes: u64,
    gzip_bytes: u64,
}

/// Immutable public pages held in memory for the server lifetime. A bundle
/// compiled into the host needs no directory beside the executable, so the
/// shared folder may contain the application itself.
#[derive(Clone)]
pub struct WebBundle(Arc<Bundle>);

impl std::fmt::Debug for WebBundle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WebBundle")
            .field("files", &self.files())
            .field("bytes", &self.bytes())
            .field("gzip_bytes", &self.0.gzip_bytes)
            .finish()
    }
}

impl WebBundle {
    /// Validate a compiled-in table with the same path rules and bounds as a
    /// directory snapshot. Original bytes are borrowed; optional compressed
    /// representations share the same total resource-byte budget.
    pub fn from_static(files: &'static [(&'static str, &'static [u8])]) -> Result<Self, Error> {
        Self::build(
            files
                .iter()
                .map(|&(path, bytes)| (path.to_owned(), Bytes::from_static(bytes))),
            true,
        )
    }

    /// Build immutable pages from a provider-validated resource snapshot.
    /// Paths and budgets are checked here; filesystem isolation belongs to the
    /// storage provider that produced the snapshot.
    pub fn from_snapshot(files: Vec<WebAsset>) -> Result<Self, Error> {
        Self::build(
            files
                .into_iter()
                .map(|file| (file.path, Bytes::from(file.bytes))),
            false,
        )
    }

    fn build(
        files: impl ExactSizeIterator<Item = (String, Bytes)>,
        require_index: bool,
    ) -> Result<Self, Error> {
        if files.len() > MAX_ASSET_FILES {
            return Err(Error::TooLarge);
        }
        let mut total = 0_u64;
        let mut map = HashMap::with_capacity(files.len());
        for (path, bytes) in files {
            RelativePath::parse(&path, false)?;
            total = total
                .checked_add(bytes.len() as u64)
                .ok_or(Error::TooLarge)?;
            if total > MAX_ASSET_BYTES {
                return Err(Error::TooLarge);
            }
            let content_type = mime_guess::from_path(&path)
                .first_or_octet_stream()
                .as_ref()
                .parse()
                .expect("MIME header");
            let asset = Asset {
                original: Representation::new(bytes),
                gzip: None,
                content_type,
            };
            if map.insert(path, asset).is_some() {
                return Err(Error::Conflict);
            }
        }
        if require_index && !map.contains_key("index.html") {
            return Err(Error::NotFound);
        }
        let mut paths: Vec<_> = map.keys().cloned().collect();
        paths.sort();
        let mut gzip_bytes = 0;
        for path in paths {
            let asset = map.get_mut(&path).expect("known asset");
            let mime = asset.content_type.to_str().expect("MIME header");
            let compressible = mime.starts_with("text/")
                || matches!(
                    mime,
                    "application/javascript"
                        | "application/json"
                        | "application/xml"
                        | "image/svg+xml"
                );
            if asset.original.bytes.len() < 1024 || !compressible {
                continue;
            }
            let available = MAX_ASSET_BYTES - total - gzip_bytes;
            let maximum = (available as usize).min(asset.original.bytes.len() - 1);
            if let Some(bytes) = compression::compress(&asset.original.bytes, maximum) {
                gzip_bytes += bytes.len() as u64;
                asset.gzip = Some(Representation::new(bytes));
            }
        }
        Ok(Self(Arc::new(Bundle {
            assets: map,
            original_bytes: total,
            gzip_bytes,
        })))
    }

    pub fn files(&self) -> usize {
        self.0.assets.len()
    }

    pub fn bytes(&self) -> u64 {
        self.0.original_bytes
    }

    pub(crate) fn serve(&self, request: Request) -> Response {
        if request.method() != Method::GET && request.method() != Method::HEAD {
            let mut response = ApiError::from(Error::Unsupported).into_response();
            *response.status_mut() = StatusCode::METHOD_NOT_ALLOWED;
            response
                .headers_mut()
                .insert(header::ALLOW, HeaderValue::from_static("GET, HEAD"));
            return response;
        }
        let Ok(decoded) = percent_encoding::percent_decode_str(request.uri().path()).decode_utf8()
        else {
            return ApiError::from(Error::InvalidPath).into_response();
        };
        let relative = decoded
            .strip_prefix('/')
            .unwrap_or(&decoded)
            .trim_end_matches('/');
        if RelativePath::parse(relative, true).is_err() {
            return ApiError::from(Error::InvalidPath).into_response();
        }
        let candidates = if relative.is_empty() {
            vec!["index.html".to_owned()]
        } else {
            vec![
                relative.to_owned(),
                format!("{relative}/index.html"),
                format!("{relative}.html"),
            ]
        };
        let Some(asset) = candidates.iter().find_map(|path| self.0.assets.get(path)) else {
            return ApiError::from(Error::NotFound).into_response();
        };
        let Some(selected) = encoding::select(request.headers(), asset.gzip.is_some()) else {
            let mut response = ApiError::from(Error::Unsupported).into_response();
            *response.status_mut() = StatusCode::NOT_ACCEPTABLE;
            response
                .headers_mut()
                .insert(header::VARY, HeaderValue::from_static("Accept-Encoding"));
            response
                .headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            // The router calculates the GET error length before stripping a
            // HEAD body, as it does for other public error responses.
            return response;
        };
        let (representation, gzip) = match selected {
            encoding::Encoding::Identity => (&asset.original, false),
            encoding::Encoding::Gzip => (asset.gzip.as_ref().expect("stored representation"), true),
        };
        let not_modified = encoding::not_modified(request.headers(), &representation.etag);
        let body = if request.method() == Method::HEAD || not_modified {
            Body::empty()
        } else {
            Body::from(representation.bytes.clone())
        };
        let mut response = Response::new(body);
        if not_modified {
            *response.status_mut() = StatusCode::NOT_MODIFIED;
        }
        let headers = response.headers_mut();
        // RFC9110 permits the selected GET length on304. Set it explicitly:
        // axum otherwise derives an incorrect zero from the empty response body.
        headers.insert(
            header::CONTENT_LENGTH,
            representation
                .bytes
                .len()
                .to_string()
                .parse()
                .expect("numeric header"),
        );
        headers.insert(header::CONTENT_TYPE, asset.content_type.clone());
        headers.insert(header::ETAG, representation.etag.clone());
        headers.insert(header::VARY, HeaderValue::from_static("Accept-Encoding"));
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=0, must-revalidate"),
        );
        if gzip {
            headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
        }
        headers.insert(
            "x-content-type-options",
            "nosniff".parse().expect("static header"),
        );
        response
    }
}
