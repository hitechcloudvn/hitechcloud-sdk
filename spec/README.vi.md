> [English](README.md) | **Tiếng Việt**

# Đặc tả API HiTechCloud

## Các tệp

- `openapi.json` — đặc tả User API production (Swagger 2.0, gốc kho), bản sao của https://api.hitechcloud.vn/openapi.json. Cập nhật bằng `curl -s https://api.hitechcloud.vn/openapi.json -o openapi.json`; CI (`tools/check_spec_paths.py`) báo lỗi khi SDK gọi path hoặc method không có trong đó.
- `postman_collection.json` — Postman collection dùng để kiểm thử
- `insomnia_config.json` — Cấu hình workspace của Insomnia

## Kiểm tra tính hợp lệ

```bash
# Kiểm tra tính hợp lệ của đặc tả OpenAPI
npx @redocly/cli lint openapi.json
```

## Tạo mã nguồn

Mã SDK được sinh từ đặc tả OpenAPI:

```bash
# Tạo SDK Python
openapi-generator generate -i openapi.json -g python -o sdk/python

# Tạo SDK Node.js
openapi-generator generate -i openapi.json -g javascript -o sdk/nodejs
```

## Tài liệu

Tài liệu API tương tác có sẵn tại:
- [developers.hitechcloud.vn/user-api](https://developers.hitechcloud.vn/user-api)
- [Swagger UI](https://developers.hitechcloud.vn/user-api)
