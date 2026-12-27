# Changelog

## 2.2.0

First release of the Dart SDK for the HiTechCloud User API: 345 methods in 38 resources (same names as the other `hitechcloud-sdk` languages), personal access token or password login with a second-factor step, refresh once on 401, bounded retries (429 any method, 502/503/504 and network errors for GET/HEAD, `Retry-After` honoured up to 30 s), typed errors and pagination.
