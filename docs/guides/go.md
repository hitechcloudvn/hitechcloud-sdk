> **English** | [Tiếng Việt](go.vi.md)

# Go SDK Guide

## Installation

```bash
go get github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2@v2.3.0
```

## Initialization

```go
package main

import (
    "github.com/hitechcloudvn/hitechcloud-sdk/sdk/go/v2"
)

func main() {
    client := hitechcloud.NewClient("your-api-key")
}
```

## Basic Usage

```go
// List all services
services, err := client.Services.ListServices(nil)
if err != nil {
    log.Fatal(err)
}
fmt.Println(services)

// Get a specific service
service, err := client.Services.GetService(123)
if err != nil {
    log.Fatal(err)
}
fmt.Println(service)

// Power operations
client.Services.StartService(123)
client.Services.StopService(123)
client.Services.RebootService(123)
```

## Testing

```go
package hitechcloud

import "testing"

func TestNewClient(t *testing.T) {
    client := NewClient("test-key")
    if client == nil {
        t.Fatal("client should not be nil")
    }
}
```

## Environment Variables

| Variable | Description |
|----------|-------------|
| `HITECHCLOUD_API_KEY` | Your API key |
| `HITECHCLOUD_BASE_URL` | Custom base URL (default: `https://developers.hitechcloud.vn`) |

## More Examples

See the [`examples/go/`](../../examples/go/) directory for complete examples.
