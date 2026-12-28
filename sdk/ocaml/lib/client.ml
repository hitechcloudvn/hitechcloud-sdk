(** HiTechCloud Client *)

type t = {
  http : Http_client.client;
  affiliate : Http_client.client;
  affiliates_advanced : Http_client.client;
  ai_factory : Http_client.client;
  auth : Http_client.client;
  bare_metal : Http_client.client;
  billing : Http_client.client;
  cart : Http_client.client;
  ceph_s3 : Http_client.client;
  cloud_gpu : Http_client.client;
  cloud_instance : Http_client.client;
  cloud_service : Http_client.client;
  cloud_vm : Http_client.client;
  collocation : Http_client.client;
  contacts : Http_client.client;
  dns : Http_client.client;
  dns_manage : Http_client.client;
  domains : Http_client.client;
  email_mfa_v2 : Http_client.client;
  hosting : Http_client.client;
  ipam : Http_client.client;
  location_v2 : Http_client.client;
  network_services : Http_client.client;
  notifications : Http_client.client;
  partner : Http_client.client;
  passkey_v2 : Http_client.client;
  pmg : Http_client.client;
  proxmox : Http_client.client;
  proxmox_backup : Http_client.client;
  service_status : Http_client.client;
  services : Http_client.client;
  ssl : Http_client.client;
  support : Http_client.client;
  url_shortener : Http_client.client;
  users : Http_client.client;
  vcloudstack : Http_client.client;
  virtualizor : Http_client.client;
  vneidekyc : Http_client.client;
  will_expired : Http_client.client;
}

let create ?(base_url = Http_client.base_url_production) ?token ?(timeout = 30) ?(max_retries = 3) () =
  let http = Http_client.create ~base_url ?token ~timeout ~max_retries () in
  { http;
    affiliate = http;
    affiliates_advanced = http;
    ai_factory = http;
    auth = http;
    bare_metal = http;
    billing = http;
    cart = http;
    ceph_s3 = http;
    cloud_gpu = http;
    cloud_instance = http;
    cloud_service = http;
    cloud_vm = http;
    collocation = http;
    contacts = http;
    dns = http;
    dns_manage = http;
    domains = http;
    email_mfa_v2 = http;
    hosting = http;
    ipam = http;
    location_v2 = http;
    network_services = http;
    notifications = http;
    partner = http;
    passkey_v2 = http;
    pmg = http;
    proxmox = http;
    proxmox_backup = http;
    service_status = http;
    services = http;
    ssl = http;
    support = http;
    url_shortener = http;
    users = http;
    vcloudstack = http;
    virtualizor = http;
    vneidekyc = http;
    will_expired = http;
  }
