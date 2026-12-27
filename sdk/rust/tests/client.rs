//! Behaviour tests against a mocked HTTP server (no network access).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use hitechcloud_sdk::{ClientBuilder, Error, ErrorKind, HiTechCloud, Method, USER_AGENT};
use serde_json::{json, Value};
use wiremock::matchers::{body_partial_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

mod common;

fn builder(server: &MockServer) -> ClientBuilder {
    HiTechCloud::builder()
        .ignore_env()
        .base_url(server.uri())
        .retry_base_delay(Duration::from_millis(1))
}

async fn count(server: &MockServer, http_method: &str, p: &str) -> usize {
    server
        .received_requests()
        .await
        .unwrap_or_default()
        .iter()
        .filter(|r| r.method.as_str() == http_method && r.url.path() == p)
        .count()
}

#[tokio::test]
async fn sends_bearer_token_and_user_agent() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/details"))
        .and(header("authorization", "Bearer hbuat_test"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"client": {"id": 1}})))
        .expect(1)
        .mount(&server)
        .await;
    let client = builder(&server)
        .token("hbuat_test")
        .user_agent("tests/1")
        .build()
        .unwrap();
    let details = client.users.get_details().await.unwrap();
    assert_eq!(details["client"]["id"], 1);
    let req = &server.received_requests().await.unwrap()[0];
    let ua = req.headers.get("user-agent").unwrap().to_str().unwrap();
    assert_eq!(ua, format!("{USER_AGENT} tests/1"));
    assert!(ua.starts_with("hitechcloud-sdk-rust/"));
}

#[tokio::test]
async fn path_parameters_body_and_query() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/service/42/vms"))
        .and(body_partial_json(json!({"label": "web-1"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"info": ["ok"]})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/service"))
        .and(query_param("status", "Active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"services": []})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/service/7/s3/buckets/my%20bucket"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[1,2]"))
        .expect(1)
        .mount(&server)
        .await;
    let client = builder(&server).token("hbuat_test").build().unwrap();
    client
        .cloud_instance
        .create(42, &json!({"label": "web-1"}))
        .await
        .unwrap();
    client.services.list(&[("status", "Active")]).await.unwrap();
    let deleted = client.ceph_s3.delete_bucket(7, "my bucket").await.unwrap();
    assert_eq!(
        deleted,
        json!({"data": [1, 2]}),
        "non-object bodies are wrapped"
    );
}

#[tokio::test]
async fn retries_get_on_503_but_not_post() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/details"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/details"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"client": {}})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/tickets"))
        .respond_with(ResponseTemplate::new(503).set_body_json(json!({"error": "busy"})))
        .mount(&server)
        .await;
    let client = builder(&server).token("hbuat_test").build().unwrap();
    client.users.get_details().await.unwrap();
    assert_eq!(count(&server, "GET", "/details").await, 3);

    let err = client
        .support
        .create_ticket(&json!({"subject": "x"}))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), Some(ErrorKind::Server));
    assert_eq!(err.status(), Some(503));
    assert_eq!(err.api().unwrap().message, "busy");
    assert_eq!(
        count(&server, "POST", "/tickets").await,
        1,
        "POST is not retried on 503"
    );
}

#[tokio::test]
async fn gives_up_after_max_retries() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/details"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&server)
        .await;
    let client = builder(&server)
        .token("hbuat_test")
        .max_retries(2)
        .build()
        .unwrap();
    let err = client.users.get_details().await.unwrap_err();
    assert_eq!(err.status(), Some(502));
    assert_eq!(count(&server, "GET", "/details").await, 3);
}

#[tokio::test]
async fn retries_429_for_post_and_honours_the_cap() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/tickets"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "0"))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/tickets"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ticket_id": 9})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/details"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "120")
                .set_body_json(json!({"error": "slow down"})),
        )
        .mount(&server)
        .await;
    let client = builder(&server).token("hbuat_test").build().unwrap();
    let created = client
        .support
        .create_ticket(&json!({"subject": "x"}))
        .await
        .unwrap();
    assert_eq!(created["ticket_id"], 9);
    assert_eq!(count(&server, "POST", "/tickets").await, 2);

    let err = client.users.get_details().await.unwrap_err();
    assert_eq!(err.kind(), Some(ErrorKind::RateLimit));
    assert_eq!(err.retry_after(), Some(120));
    assert_eq!(
        count(&server, "GET", "/details").await,
        1,
        "a Retry-After above the 30 s cap is not waited for"
    );
}

#[tokio::test]
async fn lazy_login_and_single_refresh_on_401() {
    let f = common::fake();
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/login"))
        .and(body_partial_json(
            json!({"username": f.username, "password": f.password}),
        ))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"token": "jwt-1", "refresh": "r-1"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/details"))
        .and(header("authorization", "Bearer jwt-1"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"error": "expired"})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_partial_json(json!({"refresh_token": "r-1"})))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"token": "jwt-2", "refresh": "r-2"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/details"))
        .and(header("authorization", "Bearer jwt-2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"client": {"id": 3}})))
        .mount(&server)
        .await;
    let client = builder(&server)
        .credentials(&f.username, &f.password)
        .build()
        .unwrap();
    assert!(
        client.token().is_empty(),
        "no request is sent before the first call"
    );
    let details = client.users.get_details().await.unwrap();
    assert_eq!(details["client"]["id"], 3);
    assert_eq!(client.token(), "jwt-2");
    assert_eq!(client.refresh_token(), "r-2");
    let login_req = server
        .received_requests()
        .await
        .unwrap()
        .into_iter()
        .find(|r| r.url.path() == "/login")
        .unwrap();
    assert!(login_req.headers.get("authorization").is_none());
}

#[tokio::test]
async fn refresh_does_not_loop_and_pat_is_never_refreshed() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/details"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"error": "denied"})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"error": "bad refresh"})))
        .mount(&server)
        .await;

    let jwt = builder(&server)
        .token("jwt-old")
        .refresh_token("r-old")
        .build()
        .unwrap();
    let err = jwt.users.get_details().await.unwrap_err();
    assert_eq!(err.kind(), Some(ErrorKind::Authentication));
    assert_eq!(err.api().unwrap().message, "denied");
    assert_eq!(count(&server, "POST", "/token").await, 1);
    assert_eq!(count(&server, "GET", "/details").await, 1);

    let pat = builder(&server)
        .token("hbuat_revoked")
        .refresh_token("r-old")
        .build()
        .unwrap();
    let err = pat.users.get_details().await.unwrap_err();
    assert_eq!(err.status(), Some(401));
    assert_eq!(
        count(&server, "POST", "/token").await,
        1,
        "PAT is not refreshed"
    );
}

async fn two_factor_server(code: &str) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/login"))
        .and(body_partial_json(
            json!({"code": code, "mfa": code, "mfa_token": "c-1"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"token": "jwt-mfa"})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/login"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"mfa_required": true, "mfa_token": "c-1"})),
        )
        .mount(&server)
        .await;
    server
}

#[tokio::test]
async fn two_factor_handler_code_and_typed_error() {
    let f = common::fake();
    let server = two_factor_server(&f.code).await;
    let seen = Arc::new(AtomicUsize::new(0));
    let seen2 = seen.clone();
    let handler_code = f.code.clone();
    let client = builder(&server)
        .two_factor(move |challenge: &Value| {
            assert_eq!(challenge["mfa_token"], "c-1");
            seen2.fetch_add(1, Ordering::SeqCst);
            Some(handler_code.clone())
        })
        .build()
        .unwrap();
    client.login(&f.username, &f.password).await.unwrap();
    assert_eq!(client.token(), "jwt-mfa");
    assert_eq!(seen.load(Ordering::SeqCst), 1);

    let client = builder(&server).build().unwrap();
    client
        .login_with_code(&f.username, &f.password, &f.code)
        .await
        .unwrap();
    assert_eq!(client.token(), "jwt-mfa");

    let client = builder(&server).build().unwrap();
    let err = client.login(&f.username, &f.password).await.unwrap_err();
    assert!(matches!(err, Error::TwoFactorRequired(_)));
    assert_eq!(err.two_factor_challenge().unwrap()["mfa_token"], "c-1");
    assert!(client.token().is_empty());
}

#[tokio::test]
async fn maps_error_responses() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/service/1"))
        .respond_with(
            ResponseTemplate::new(404)
                .set_body_json(json!({"error": "Service not found", "code": "not_found"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/details"))
        .respond_with(
            ResponseTemplate::new(422).set_body_json(json!({"errors": ["email invalid"]})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/invoice"))
        .respond_with(ResponseTemplate::new(403).set_body_string("<html>denied</html>"))
        .mount(&server)
        .await;
    let client = builder(&server).token("hbuat_test").build().unwrap();

    let err = client.services.get(1).await.unwrap_err();
    let api = err.api().unwrap();
    assert_eq!(api.kind, ErrorKind::NotFound);
    assert_eq!(api.status, 404);
    assert_eq!(api.code.as_deref(), Some("not_found"));
    assert_eq!(api.message, "Service not found");
    assert!(api.body.contains("Service not found"));
    assert_eq!(err.to_string(), "hitechcloud: HTTP 404: Service not found");

    let err = client
        .users
        .update_details(&json!({"email": "x"}))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), Some(ErrorKind::Validation));
    assert_eq!(err.api().unwrap().message, "email invalid");

    let err = client.billing.list_invoices(&[]).await.unwrap_err();
    assert_eq!(err.kind(), Some(ErrorKind::Authorization));
    assert_eq!(err.api().unwrap().body, "<html>denied</html>");
}

#[tokio::test]
async fn paginates_until_last_page() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/tickets"))
        .and(query_param("page", "0"))
        .and(query_param("perpage", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"tickets": [{"id": 1}, {"id": 2}], "page": {"current": 0, "total": 2}}),
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/tickets"))
        .and(query_param("page", "1"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"tickets": [{"id": 3}], "page": {"current": 1, "total": 2}})),
        )
        .mount(&server)
        .await;
    let client = builder(&server).token("hbuat_test").build().unwrap();
    let all = client
        .paginate("/tickets", "tickets")
        .per_page(2)
        .collect_all()
        .await
        .unwrap();
    let ids: Vec<i64> = all.iter().map(|t| t["id"].as_i64().unwrap()).collect();
    assert_eq!(ids, vec![1, 2, 3]);
    assert_eq!(count(&server, "GET", "/tickets").await, 2);
}

#[tokio::test]
async fn paginator_stops_on_empty_or_repeated_page() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/domain"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"domains": [{"id": 1}]})))
        .mount(&server)
        .await;
    let client = builder(&server).token("hbuat_test").build().unwrap();
    let mut pages = client.paginate("/domain", "domains");
    assert_eq!(pages.next_page().await.unwrap().unwrap().len(), 1);
    assert!(pages.next_page().await.unwrap().is_none());
    assert_eq!(count(&server, "GET", "/domain").await, 2);
}

#[tokio::test]
async fn logout_clears_tokens_and_generic_request() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/logout"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": true})))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/custom"))
        .respond_with(|req: &Request| {
            let body: Value = serde_json::from_slice(&req.body).unwrap();
            ResponseTemplate::new(200).set_body_json(json!({"echo": body}))
        })
        .mount(&server)
        .await;
    let client = builder(&server)
        .token("jwt-a")
        .refresh_token("r-a")
        .build()
        .unwrap();
    let echoed = client
        .request(Method::PATCH, "/custom", Some(&json!({"a": 1})), &[])
        .await
        .unwrap();
    assert_eq!(echoed["echo"]["a"], 1);
    client.logout().await.unwrap();
    assert!(client.token().is_empty());
    assert!(client.refresh_token().is_empty());
}

#[tokio::test]
async fn network_errors_are_typed() {
    let listener = std::net::TcpListener::bind("localhost:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let client = HiTechCloud::builder()
        .ignore_env()
        .base_url(format!("http://{addr}"))
        .token("hbuat_test")
        .max_retries(1)
        .retry_base_delay(Duration::from_millis(1))
        .build()
        .unwrap();
    let err = client.users.get_details().await.unwrap_err();
    assert!(
        matches!(err, Error::Network { timeout: false, .. }),
        "{err:?}"
    );
    assert_eq!(err.status(), None);
}

#[tokio::test]
async fn timeouts_are_reported() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/tickets"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(5)))
        .mount(&server)
        .await;
    let client = builder(&server)
        .token("hbuat_test")
        .timeout(Duration::from_millis(100))
        .build()
        .unwrap();
    let err = client.support.create_ticket(&json!({})).await.unwrap_err();
    assert!(err.is_timeout(), "{err:?}");
}

#[test]
fn invalid_base_url_is_rejected() {
    let err = HiTechCloud::builder()
        .ignore_env()
        .base_url("not a url")
        .build()
        .unwrap_err();
    assert!(matches!(err, Error::Config(_)));
    let client = HiTechCloud::builder()
        .ignore_env()
        .base_url("ote")
        .build()
        .unwrap();
    assert_eq!(client.base_url(), "https://ote.hitechcloud.vn/api");
}

#[tokio::test]
async fn credentials_are_not_sent_over_plain_http() {
    let f = common::fake();
    let err = HiTechCloud::builder()
        .ignore_env()
        .base_url("http://api.example.test/api")
        .credentials(&f.username, &f.password)
        .build()
        .unwrap_err();
    assert!(matches!(err, Error::Config(_)), "{err:?}");

    // Built without credentials, then given some: refused before anything is sent.
    let client = HiTechCloud::builder()
        .ignore_env()
        .base_url("http://api.example.test/api")
        .build()
        .unwrap();
    let err = client.login(&f.username, &f.password).await.unwrap_err();
    assert!(matches!(err, Error::Config(_)), "{err:?}");
    client.set_token(f.password.clone());
    let err = client.users.get_details().await.unwrap_err();
    assert!(matches!(err, Error::Config(_)), "{err:?}");
}
