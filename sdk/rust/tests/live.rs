//! Live read-only checks. They run only when `HITECHCLOUD_TOKEN` or
//! `HITECHCLOUD_USERNAME` / `HITECHCLOUD_PASSWORD` are set (CI skips them).

use hitechcloud_sdk::HiTechCloud;

fn configured() -> bool {
    let set = |k: &str| std::env::var(k).is_ok_and(|v| !v.trim().is_empty());
    set("HITECHCLOUD_TOKEN") || (set("HITECHCLOUD_USERNAME") && set("HITECHCLOUD_PASSWORD"))
}

#[tokio::test]
async fn live_read_only() {
    if !configured() {
        eprintln!("skipped: set HITECHCLOUD_TOKEN or HITECHCLOUD_USERNAME/HITECHCLOUD_PASSWORD");
        return;
    }
    let client = HiTechCloud::new().expect("client");
    let details = client.users.get_details().await.expect("GET /details");
    assert!(details.get("client").is_some(), "details without client");
    client.services.list(&[]).await.expect("GET /service");
    client.domains.list(&[]).await.expect("GET /domain");
    client
        .billing
        .list_invoices(&[])
        .await
        .expect("GET /invoice");
    client.billing.get_balance().await.expect("GET /balance");
    let tickets = client
        .paginate("/tickets", "tickets")
        .per_page(10)
        .collect_all()
        .await
        .expect("GET /tickets");
    let _ = tickets;
}
