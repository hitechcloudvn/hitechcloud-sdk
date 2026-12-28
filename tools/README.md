> **English** | [Tiếng Việt](README.vi.md)

# Development Tools

Tools for developing and testing the HiTechCloud SDK.

## Scripts

- `generate_sdk.py` — Generate SDK code from OpenAPI spec
- `validate_spec.py` — Validate the OpenAPI specification
- `run_tests.sh` — Run tests for all language SDKs
- `check_endpoints.py` — Verify all endpoints are implemented
- `check_spec_paths.py` — Fail when an SDK calls a path/method that is not in `openapi.json` (runs in CI)

## Usage

```bash
# Validate the spec
python3 tools/validate_spec.py

# Every SDK call must exist in openapi.json (path + method)
python3 tools/check_spec_paths.py

# Check endpoint coverage
python3 tools/check_endpoints.py

# Run all tests
bash tools/run_tests.sh
```
