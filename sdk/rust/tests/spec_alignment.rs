//! Requests changed in 2.3.0 to match the User API spec, and methods without a spec endpoint.

use std::time::Duration;

use hitechcloud_sdk::{Error, HiTechCloud};
use serde_json::{json, Value};
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn client(server: &MockServer) -> HiTechCloud {
    HiTechCloud::builder()
        .ignore_env()
        .base_url(server.uri())
        .retry_base_delay(Duration::from_millis(1))
        .token("t")
        .build()
        .unwrap()
}

async fn expect(server: &MockServer, m: &str, p: &str) {
    Mock::given(method(m))
        .and(path(p))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"success": true})))
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test]
async fn spec_aligned_requests() {
    let server = MockServer::start().await;
    for (m, p) in [
        ("POST", "/domain/7/sync"),
        ("GET", "/domain/7/emforwarding"),
        ("PUT", "/domain/7/emforwarding"),
        ("PUT", "/domain/7/dnssec"),
        ("DELETE", "/domain/7/dnssec/k1"),
        ("POST", "/service/5/ips/9"),
        ("POST", "/service/5/poweroff"),
        ("POST", "/service/5/poweron"),
        ("POST", "/service/5/reboot"),
        ("GET", "/service/5/bandwidth"),
    ] {
        expect(&server, m, p).await;
    }
    Mock::given(method("POST"))
        .and(path("/domain/lookup"))
        .and(body_json(json!({"name": "example.vn"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"available": true})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/service/5/vms/3/ips"))
        .and(query_param("iface", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ips": []})))
        .expect(1)
        .mount(&server)
        .await;
    let c = client(&server).await;
    let empty = json!({});
    c.domains.sync(7).await.unwrap();
    c.domains.get_email_forwarding(7).await.unwrap();
    c.domains
        .set_email_forwarding(7, &json!({"from": "a"}))
        .await
        .unwrap();
    c.domains.check_availability("example.vn").await.unwrap();
    c.dns_manage
        .create_dnssec(7, &json!({"flags": 257}))
        .await
        .unwrap();
    c.dns_manage
        .delete_dnssec(7, &json!({"key": "k1"}))
        .await
        .unwrap();
    c.bare_metal.update_ip(5, "9", &empty).await.unwrap();
    c.bare_metal.power_action(5, "off").await.unwrap();
    c.bare_metal.power_action(5, "poweron").await.unwrap();
    c.bare_metal.power_action(5, "Restart").await.unwrap();
    c.hosting.get_bandwidth_graphs(5).await.unwrap();
    c.cloud_instance.get_interface_ips(5, 3, "1").await.unwrap();
}

fn assert_not_available(r: Result<Value, Error>) {
    match r {
        Err(e @ Error::EndpointNotAvailable { .. }) => {
            assert!(e
                .to_string()
                .contains("not available in the HiTechCloud User API"));
        }
        Ok(_) => panic!("expected EndpointNotAvailable, got Ok"),
        Err(_) => panic!("expected EndpointNotAvailable, got another error"),
    }
}

#[tokio::test]
async fn endpoint_not_available_sends_nothing() {
    let server = MockServer::start().await;
    let c = client(&server).await;
    let empty = json!({});
    assert_not_available(c.proxmox_backup.get_connection_info(1).await);
    assert_not_available(c.proxmox_backup.revoke_token(1).await);
    assert_not_available(c.cloud_instance.list_storage(1, 2).await);
    assert_not_available(c.cloud_instance.get_rdns(1, 2).await);
    assert_not_available(c.cloud_instance.add_ip(1, 2, &empty).await);
    assert_not_available(c.cloud_service.set_hostname(1, 2, &empty).await);
    assert_not_available(c.email_mfa_v2.disable_mfa().await);
    assert_not_available(c.passkey_v2.disable_mfa("client", 1).await);
    assert_not_available(c.vneidekyc.get_client_status(1).await);
    assert!(matches!(
        c.bare_metal.power_action(1, "explode").await,
        Err(Error::InvalidArgument(_))
    ));
    assert!(matches!(
        c.dns_manage.delete_dnssec(1, &empty).await,
        Err(Error::InvalidArgument(_))
    ));
    assert!(server
        .received_requests()
        .await
        .unwrap_or_default()
        .is_empty());
}
