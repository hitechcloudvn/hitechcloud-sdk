//! Blocking client (feature `blocking`) against a mocked HTTP server.
#![cfg(feature = "blocking")]

use std::time::Duration;

use hitechcloud_sdk::{blocking, ErrorKind};
use serde_json::json;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

mod common;

#[test]
fn blocking_client_calls_resources_and_paginates() {
    let f = common::fake();
    // The mock server runs on its own runtime; the blocking client runs its own as well.
    let rt = tokio::runtime::Runtime::new().unwrap();
    let server =
        rt.block_on(async {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(path("/login"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(json!({"token": "jwt-b", "refresh": "r-b"})),
                )
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path("/balance"))
                .and(header("authorization", "Bearer jwt-b"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({"balance": "10.00"})))
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path("/tickets"))
                .and(query_param("page", "0"))
                .respond_with(ResponseTemplate::new(200).set_body_json(
                    json!({"tickets": [{"id": 1}], "page": {"current": 0, "total": 1}}),
                ))
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path("/service/5"))
                .respond_with(ResponseTemplate::new(404).set_body_json(json!({"error": "nope"})))
                .mount(&server)
                .await;
            server
        });

    let client = blocking::HiTechCloud::builder()
        .ignore_env()
        .base_url(server.uri())
        .credentials(&f.username, &f.password)
        .retry_base_delay(Duration::from_millis(1))
        .build_blocking()
        .unwrap();
    let balance = client.billing.get_balance().unwrap();
    assert_eq!(balance["balance"], "10.00");
    assert_eq!(client.token(), "jwt-b");
    let tickets = client
        .paginate("/tickets", "tickets")
        .collect_all()
        .unwrap();
    assert_eq!(tickets.len(), 1);
    let err = client.services.get(5).unwrap_err();
    assert_eq!(err.kind(), Some(ErrorKind::NotFound));
    drop(server);
}
