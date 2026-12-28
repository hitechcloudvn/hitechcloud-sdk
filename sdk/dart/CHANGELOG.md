# Changelog

## 2.3.0

Aligned with the User API spec (`openapi.json`, 297 paths). Fixed: `domains.sync` (POST), `domains.getEmailForwarding`/`setEmailForwarding` (`/domain/{id}/emforwarding`), `domains.checkAvailability` (POST `/domain/lookup`), `dnsManage.createDnssec` (PUT), `dnsManage.deleteDnssec` (DELETE `/domain/{id}/dnssec/{key}`, key from `data['key']`), `bareMetal.updateIp` (POST), `bareMetal.powerAction` (POST `/service/{id}/poweron|poweroff|reboot`), `hosting.getBandwidthGraphs` (`/service/{id}/bandwidth`), `cloudInstance.getInterfaceIps` (`/service/{id}/vms/{vmid}/ips?iface=`). Deprecated, fail with the new `EndpointNotAvailableException` without a request: `proxmoxBackup`, `passkeyV2`, `emailMfaV2`, `vneidekyc`, `cloudInstance` getDiskUsage/listStorage/resizeStorage/listImages/createImage/addIp/deleteIp/getRdns/setRdns/rebuildNetwork, `cloudService.setHostname`.

## 2.2.0

First release of the Dart SDK for the HiTechCloud User API: 345 methods in 38 resources (same names as the other `hitechcloud-sdk` languages), personal access token or password login with a second-factor step, refresh once on 401, bounded retries (429 any method, 502/503/504 and network errors for GET/HEAD, `Retry-After` honoured up to 30 s), typed errors and pagination.
