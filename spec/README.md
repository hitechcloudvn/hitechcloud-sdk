> **English** | [Tiếng Việt](README.vi.md)

# HiTechCloud API Specification

## Files

- `openapi.json` — the production User API specification (Swagger 2.0, root of repo), a copy of https://api.hitechcloud.vn/openapi.json. Refresh it with `curl -s https://api.hitechcloud.vn/openapi.json -o openapi.json`; CI (`tools/check_spec_paths.py`) fails when an SDK calls a path or method that is not in it.
- `postman_collection.json` — Postman collection for testing
- `insomnia_config.json` — Insomnia workspace config

## Validation

```bash
# Validate the OpenAPI spec
npx @redocly/cli lint openapi.json
```

## Code Generation

The SDK code is generated from the OpenAPI spec:

```bash
# Generate Python SDK
openapi-generator generate -i openapi.json -g python -o sdk/python

# Generate Node.js SDK
openapi-generator generate -i openapi.json -g javascript -o sdk/nodejs
```

## Documentation

Interactive API documentation is available at:
- [developers.hitechcloud.vn/user-api](https://developers.hitechcloud.vn/user-api)
- [Swagger UI](https://developers.hitechcloud.vn/user-api)
