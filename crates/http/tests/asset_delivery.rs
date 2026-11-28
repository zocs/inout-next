use axum::{body::Body, response::Response, Router};
use flate2::read::GzDecoder;
use http::{header, Request, StatusCode};
use http_body_util::BodyExt;
use share_http::{router_with_store, ServerConfig, WebBundle};
use share_storage::{FsStore, MAX_ASSET_BYTES};
use std::{io::Read, sync::Arc};
use tower::ServiceExt;

static TEXT: &[u8] = &[b'a'; 4096];
static PAGES: &[(&str, &[u8])] = &[
    ("index.html", TEXT),
    ("_next/app.js", TEXT),
    ("short.txt", b"small public page"),
];
const IDENTITY_ETAG: &str = "\"c93eee2d0db02f10acc7460d9576e122dcf8cd53c4bf8dfcae1b3e74ebcfff5a\"";

struct Fixture {
    _share: tempfile::TempDir,
    router: Router,
}

fn embedded(pages: &'static [(&'static str, &'static [u8])]) -> Fixture {
    let share = tempfile::tempdir().unwrap();
    std::fs::write(share.path().join("user.txt"), TEXT).unwrap();
    let mut config = ServerConfig::new(share.path().to_owned(), "127.0.0.1:0".parse().unwrap());
    config.key = Some("asset-delivery-public-test-key".into());
    config.writable = true;
    config.web_bundle = Some(WebBundle::from_static(pages).unwrap());
    let router = router_with_store(&config, Arc::new(FsStore::new(share.path()).unwrap())).unwrap();
    Fixture {
        _share: share,
        router,
    }
}

async fn request(router: &Router, method: &str, path: &str, headers: &[(&str, &str)]) -> Response {
    let mut builder = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    router
        .clone()
        .oneshot(builder.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn bytes(response: Response) -> bytes::Bytes {
    response.into_body().collect().await.unwrap().to_bytes()
}

fn decoded(encoded: &[u8]) -> Vec<u8> {
    let mut output = Vec::new();
    GzDecoder::new(encoded).read_to_end(&mut output).unwrap();
    output
}

#[tokio::test]
async fn public_gzip_is_smaller_and_decodes_to_the_exact_trusted_page() {
    // Removing encoding selection or compressing a pathname instead of the
    // immutable bytes breaks the wire headers or independent decoded content.
    let fixture = embedded(PAGES);
    let response = request(&fixture.router, "GET", "/", &[("accept-encoding", "gzip")]).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_ENCODING], "gzip");
    assert_eq!(response.headers()[header::VARY], "Accept-Encoding");
    assert_eq!(
        response.headers()[header::CACHE_CONTROL],
        "public, max-age=0, must-revalidate"
    );
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
    assert_eq!(response.headers()[header::CONTENT_TYPE], "text/html");
    let length: usize = response.headers()[header::CONTENT_LENGTH]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    let encoded = bytes(response).await;
    assert_eq!(encoded.len(), length);
    assert!(length < 4096);
    assert_eq!(decoded(&encoded), TEXT);
}

#[tokio::test]
async fn quality_weights_and_explicit_exclusions_select_only_acceptable_encodings() {
    // Blind substring matching would compress gzip;q=0 or ignore the client's
    // preferred identity, wildcard exclusion, duplicate veto or repeated field.
    let fixture = embedded(PAGES);
    let cases: &[(&[&str], Option<&str>)] = &[
        (&["gzip"], Some("gzip")),
        (&[], Some("identity")),
        (&[""], Some("identity")),
        (&["br"], Some("identity")),
        (&["gzip;q=0"], Some("identity")),
        (&["gzip;q=0.5"], Some("identity")),
        (&["gzip;q=0.4, identity;q=0.9"], Some("identity")),
        (&["gzip;q=0.9, identity;q=0.4"], Some("gzip")),
        (&["*;q=1"], Some("gzip")),
        (&["gzip;q=0, *;q=1"], Some("identity")),
        (&["gzip;q=0.4, *;q=0"], Some("gzip")),
        (&["GZip;Q=1.000, identity;q=0.3"], Some("gzip")),
        (&["gzip;q=1.001"], Some("identity")),
        (&["gzip;q=.5"], Some("identity")),
        (&["gzip;q=NaN"], Some("identity")),
        (&["gzip;level=1"], Some("identity")),
        (&["gzip;q=1, gzip;q=0"], Some("identity")),
        (&["gzip;q=0.5", "identity;q=0.2"], Some("gzip")),
        (&["gzip", "gzip;q=0"], Some("identity")),
        (&["gzip;q=0, identity;q=0"], None),
        (&["br, identity;q=0"], None),
        (&["*;q=0"], None),
        (&["identity;q=0, *;q=0"], None),
    ];
    for (values, expected) in cases {
        let headers: Vec<_> = values
            .iter()
            .map(|value| ("accept-encoding", *value))
            .collect();
        let response = request(&fixture.router, "GET", "/", &headers).await;
        if let Some(encoding) = expected {
            assert_eq!(response.status(), StatusCode::OK, "{values:?}");
            if *encoding == "gzip" {
                assert_eq!(
                    response.headers()[header::CONTENT_ENCODING],
                    "gzip",
                    "{values:?}"
                );
                assert_eq!(decoded(&bytes(response).await), TEXT, "{values:?}");
            } else {
                assert!(
                    response.headers().get(header::CONTENT_ENCODING).is_none(),
                    "{values:?}"
                );
                assert_eq!(bytes(response).await, TEXT, "{values:?}");
            }
        } else {
            assert_eq!(response.status(), StatusCode::NOT_ACCEPTABLE, "{values:?}");
            assert_eq!(response.headers()[header::VARY], "Accept-Encoding");
            assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
            assert!(response.headers().get(header::ETAG).is_none());
        }
    }
}

#[tokio::test]
async fn head_uses_the_get_representation_headers_without_a_body() {
    // Returning raw length for encoded HEAD corrupts cache/proxy metadata.
    let fixture = embedded(PAGES);
    for headers in [vec![], vec![("accept-encoding", "gzip")]] {
        let get = request(&fixture.router, "GET", "/_next/app.js", &headers).await;
        let head = request(&fixture.router, "HEAD", "/_next/app.js", &headers).await;
        assert!(head.headers().get(header::ETAG).is_some());
        assert_eq!(get.status(), head.status());
        for name in [
            header::CONTENT_LENGTH,
            header::CONTENT_TYPE,
            header::CONTENT_ENCODING,
            header::ETAG,
            header::VARY,
            header::CACHE_CONTROL,
        ] {
            assert_eq!(
                get.headers().get(&name),
                head.headers().get(&name),
                "{name}"
            );
        }
        assert!(bytes(head).await.is_empty());
    }
}

#[tokio::test]
async fn etags_identify_encoded_bytes_and_conditional_requests_reuse_only_the_selected_variant() {
    // Reusing the identity validator for gzip would falsely validate a different
    // stored representation; missing weak/list parsing loses revalidation.
    let fixture = embedded(PAGES);
    let identity = request(&fixture.router, "GET", "/", &[]).await;
    let identity_tag = identity
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(identity_tag, IDENTITY_ETAG);
    let identity_length = identity.headers()[header::CONTENT_LENGTH].clone();
    assert_eq!(identity_length, "4096");
    let gzip = request(&fixture.router, "GET", "/", &[("accept-encoding", "gzip")]).await;
    let gzip_tag = gzip
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let gzip_length = gzip.headers()[header::CONTENT_LENGTH].clone();
    assert_ne!(gzip_tag, identity_tag);
    for (encoding, tag, other, length) in [
        ("identity", &identity_tag, &gzip_tag, &identity_length),
        ("gzip", &gzip_tag, &identity_tag, &gzip_length),
    ] {
        for conditional in [
            tag.clone(),
            format!("W/{tag}"),
            format!("W/\"other,tag\", {tag}"),
            "*".into(),
            format!(",,{tag},,"),
        ] {
            for method in ["GET", "HEAD"] {
                let response = request(
                    &fixture.router,
                    method,
                    "/",
                    &[
                        ("accept-encoding", encoding),
                        ("if-none-match", &conditional),
                    ],
                )
                .await;
                assert_eq!(response.status(), StatusCode::NOT_MODIFIED, "{conditional}");
                assert_eq!(response.headers()[header::ETAG].to_str().unwrap(), tag);
                assert_eq!(response.headers()[header::VARY], "Accept-Encoding");
                // RFC9110 permits304 length metadata only when it equals the
                // complete selected GET representation, never the empty body.
                if let Some(actual) = response.headers().get(header::CONTENT_LENGTH) {
                    assert_eq!(actual, length, "304 {method} {conditional}");
                }
                assert!(bytes(response).await.is_empty());
            }
        }
        let response = request(
            &fixture.router,
            "GET",
            "/",
            &[("accept-encoding", encoding), ("if-none-match", other)],
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = request(
            &fixture.router,
            "GET",
            "/",
            &[
                ("accept-encoding", encoding),
                ("if-none-match", "\"different\""),
                ("if-none-match", tag),
            ],
        )
        .await;
        assert_eq!(response.status(), StatusCode::NOT_MODIFIED);
    }
}

#[tokio::test]
async fn malformed_validators_never_hide_a_required_response_body() {
    // A comma split that finds a matching fragment inside an invalid field can
    // incorrectly return304 even though the client has no valid cached copy.
    let fixture = embedded(PAGES);
    let tag = IDENTITY_ETAG;
    for condition in [
        format!("junk, {tag}"),
        format!("w/{tag}"),
        format!("W/ {tag}"),
        format!("{tag} trailing"),
        format!("*, {tag}"),
        tag.trim_matches('"').to_owned(),
        "\"unclosed".into(),
        ",,".into(),
    ] {
        let response = request(
            &fixture.router,
            "GET",
            "/",
            &[("if-none-match", &condition)],
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK, "{condition}");
        assert_eq!(bytes(response).await, TEXT);
    }
    let response = request(
        &fixture.router,
        "GET",
        "/",
        &[("if-none-match", tag), ("if-none-match", "junk")],
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(bytes(response).await, TEXT);
}

#[tokio::test]
async fn small_public_pages_keep_identity_and_reject_gzip_only_when_no_variant_is_stored() {
    let fixture = embedded(PAGES);
    let response = request(
        &fixture.router,
        "GET",
        "/short.txt",
        &[("accept-encoding", "gzip")],
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers().get(header::CONTENT_ENCODING).is_none());
    assert_eq!(bytes(response).await, b"small public page"[..]);
    let response = request(
        &fixture.router,
        "HEAD",
        "/short.txt",
        &[("accept-encoding", "gzip, identity;q=0")],
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_ACCEPTABLE);
}

#[tokio::test]
async fn gzip_and_original_payloads_share_the_existing_bundle_byte_budget() {
    // A per-variant cap would retain up to twice the original public payload
    // budget. Observe each offered encoded size through real HEAD responses.
    let filler: &'static [u8] =
        Box::leak(vec![0_u8; MAX_ASSET_BYTES as usize - 8192 - 64].into_boxed_slice());
    let pages = Box::leak(
        vec![
            ("index.html", TEXT),
            ("_next/app.js", TEXT),
            ("filler.bin", filler),
        ]
        .into_boxed_slice(),
    );
    let fixture = embedded(pages);
    let original_bytes = MAX_ASSET_BYTES - 64;
    let mut encoded_bytes = 0_u64;
    let mut variants = 0;
    for path in ["/", "/_next/app.js"] {
        let response = request(
            &fixture.router,
            "HEAD",
            path,
            &[("accept-encoding", "gzip, identity;q=0")],
        )
        .await;
        if response.status() == StatusCode::OK {
            assert_eq!(response.headers()[header::CONTENT_ENCODING], "gzip");
            encoded_bytes += response.headers()[header::CONTENT_LENGTH]
                .to_str()
                .unwrap()
                .parse::<u64>()
                .unwrap();
            variants += 1;
        } else {
            assert_eq!(response.status(), StatusCode::NOT_ACCEPTABLE);
            let identity = request(&fixture.router, "HEAD", path, &[]).await;
            assert_eq!(identity.status(), StatusCode::OK);
            assert_eq!(identity.headers()[header::CONTENT_LENGTH], "4096");
        }
    }
    assert!(
        variants > 0,
        "a beneficial variant fits in the64byte cache budget"
    );
    assert!(original_bytes + encoded_bytes <= MAX_ASSET_BYTES);
}

#[tokio::test]
async fn directory_snapshots_keep_cached_content_immutable_and_restart_changes_the_validator() {
    let share = tempfile::tempdir().unwrap();
    let web = tempfile::tempdir().unwrap();
    std::fs::write(web.path().join("index.html"), TEXT).unwrap();
    let mut config = ServerConfig::new(share.path().to_owned(), "127.0.0.1:0".parse().unwrap());
    config.web_dir = Some(web.path().to_owned());
    let store = Arc::new(FsStore::new(share.path()).unwrap());
    let router = router_with_store(&config, store.clone()).unwrap();
    let original = request(&router, "GET", "/", &[("accept-encoding", "gzip")]).await;
    let tag = original
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(decoded(&bytes(original).await), TEXT);
    std::fs::write(web.path().join("index.html"), vec![b'b'; 4096]).unwrap();
    let unchanged = request(
        &router,
        "GET",
        "/",
        &[("accept-encoding", "gzip"), ("if-none-match", &tag)],
    )
    .await;
    assert_eq!(unchanged.status(), StatusCode::NOT_MODIFIED);
    let restarted = router_with_store(&config, store).unwrap();
    let changed = request(
        &restarted,
        "GET",
        "/",
        &[("accept-encoding", "gzip"), ("if-none-match", &tag)],
    )
    .await;
    assert_eq!(changed.status(), StatusCode::OK);
    assert_ne!(changed.headers()[header::ETAG].to_str().unwrap(), tag);
    assert_eq!(decoded(&bytes(changed).await), vec![b'b'; 4096]);
}

#[tokio::test]
async fn conditional_public_delivery_does_not_compress_or_bypass_authorized_file_ranges() {
    let fixture = embedded(PAGES);
    let denied = request(
        &fixture.router,
        "GET",
        "/api/v1/content?path=user.txt",
        &[("accept-encoding", "gzip"), ("if-none-match", "*")],
    )
    .await;
    assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
    let response = request(
        &fixture.router,
        "GET",
        "/api/v1/content?path=user.txt&inline=1",
        &[
            ("authorization", "Bearer asset-delivery-public-test-key"),
            ("accept-encoding", "gzip"),
            ("if-none-match", "*"),
            ("range", "bytes=10-19"),
        ],
    )
    .await;
    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    assert!(response.headers().get(header::CONTENT_ENCODING).is_none());
    assert_eq!(
        response.headers()[header::CONTENT_RANGE],
        "bytes 10-19/4096"
    );
    assert_eq!(bytes(response).await, b"aaaaaaaaaa"[..]);
    let missing = request(
        &fixture.router,
        "GET",
        "/missing",
        &[("if-none-match", "*")],
    )
    .await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    let unsupported = request(&fixture.router, "POST", "/", &[("if-none-match", "*")]).await;
    assert_eq!(unsupported.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn public_rejections_advertise_the_available_safe_methods() {
    let fixture = embedded(PAGES);
    let response = request(&fixture.router, "POST", "/", &[]).await;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(
        response
            .headers()
            .get(header::ALLOW)
            .map(|value| value.to_str().unwrap()),
        Some("GET, HEAD")
    );
}

#[tokio::test]
async fn public_rejections_keep_the_get_error_metadata_on_head() {
    let fixture = embedded(PAGES);
    let headers = [
        ("accept-encoding", "gzip, identity;q=0"),
        ("if-none-match", "*"),
    ];
    let get = request(&fixture.router, "GET", "/short.txt", &headers).await;
    let head = request(&fixture.router, "HEAD", "/short.txt", &headers).await;
    assert_eq!(get.status(), StatusCode::NOT_ACCEPTABLE);
    assert_eq!(head.status(), get.status());
    assert_eq!(get.headers()[header::CACHE_CONTROL], "no-store");
    assert!(get.headers().get(header::ETAG).is_none());
    let length = get.headers()[header::CONTENT_LENGTH].clone();
    let contents = bytes(get).await;
    assert!(!contents.is_empty());
    assert_eq!(length, contents.len().to_string());
    assert_eq!(head.headers()[header::CONTENT_LENGTH], length);
    assert_eq!(head.headers()[header::VARY], "Accept-Encoding");
    assert_eq!(head.headers()[header::CACHE_CONTROL], "no-store");
    assert!(bytes(head).await.is_empty());
}
