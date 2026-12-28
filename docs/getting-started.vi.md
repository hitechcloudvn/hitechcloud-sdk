> [English](getting-started.md) | **Tiếng Việt**

# Bắt đầu

## Cài đặt

Chọn ngôn ngữ của bạn và cài đặt SDK:

### Python
```bash
pip install "hitechcloud-sdk @ git+https://github.com/hitechcloudvn/hitechcloud-sdk@v2.3.0#subdirectory=sdk/python"
```

### Node.js
```bash
npm install https://github.com/hitechcloudvn/hitechcloud-sdk/releases/download/v2.3.0/hitechcloud-sdk-2.3.0.tgz
```

### PHP
```bash
composer require hitechcloud/sdk
```

### Go
```bash
go get github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2@v2.3.0
```

### Ruby
```bash
# Gemfile
gem "hitechcloud", git: "https://github.com/hitechcloudvn/hitechcloud-sdk", glob: "sdk/ruby/*.gemspec", tag: "v2.3.0"
```

### Java
```xml
<dependency>
    <groupId>vn.hitechcloud</groupId>
    <artifactId>hitechcloud-sdk</artifactId>
    <version>2.3.0</version> <!-- GitHub Packages: https://maven.pkg.github.com/hitechcloudvn/hitechcloud-sdk -->
</dependency>
```

### C#
```bash
git clone --depth 1 -b v2.3.0 https://github.com/hitechcloudvn/hitechcloud-sdk && dotnet add reference hitechcloud-sdk/sdk/csharp/HiTechCloud.SDK.csproj
```

## Xác thực

Mọi lời gọi API đều cần xác thực bằng API key hoặc Bearer token.

```python
from hitechcloud import HiTechCloud

client = HiTechCloud(api_key="your-api-key")
# hoặc / or
client = HiTechCloud(token="your-bearer-token")
```

Xem [Xác thực](authentication.vi.md) để biết chi tiết.
