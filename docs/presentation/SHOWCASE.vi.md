<p align="center"><img src="images/banner-vi.png" alt="SDK User API HiTechCloud"></p>

# Showcase: SDK User API HiTechCloud

[English](SHOWCASE.md) · **Tiếng Việt** · [Về README](../../README.vi.md)

Dịch vụ, tên miền, DNS, hoá đơn và phiếu hỗ trợ của tài khoản HiTechCloud trong 11 ngôn ngữ.

Tải về: [PowerPoint](hitechcloud-sdk-vi.pptx) · [PDF](hitechcloud-sdk-vi.pdf)

## Làm việc với tài khoản bằng mã

| Trước đây | Với dự án này |
| --- | --- |
| Việc lặp lại phải bấm từng bước trên cổng | Viết script cho dịch vụ, bản ghi DNS, phiếu hỗ trợ |
| Tự viết đăng nhập, làm mới token, mã hai lớp | Client lo sẵn |
| Muốn thử phải đụng dịch vụ thật | Preset ote dùng sandbox |

## Các SDK v2 có chung

<img src="images/features-vi.png" alt="Ba cách đăng nhập; Thử lại có giới hạn; Lỗi có kiểu; Phân trang; Sandbox OTE; Đường dẫn được đối chiếu">

## Từ token đến kết quả

<img src="images/flow-vi.png" alt="Tạo token → Đặt biến môi trường → Gọi một nhóm → Xử lý lỗi">

## Trong kho mã có gì

| Thành phần | Nhiệm vụ |
| --- | --- |
| sdk/ (v2) | Python, Node.js, PHP, Go, Ruby, Java, C#, Kotlin, Swift, Rust, Dart |
| sdk/ (v1) | R, Julia, Shell, PowerShell, C và ngôn ngữ khác; không kiểm trong CI |
| openapi.json, spec/ | Bản sao đặc tả production |
| docs/, examples/ | Hướng dẫn hai ngôn ngữ và ví dụ chạy được |
| tools/ | Kiểm mọi lời gọi của SDK có trong đặc tả |

## Yêu cầu đầu tiên

1. Tạo token cá nhân hoặc dùng tài khoản demo OTE
2. Cài SDK theo ngôn ngữ của bạn
3. Đọc số dư hoặc danh sách dịch vụ

```bash
R=https://github.com/hitechcloudvn/hitechcloud-sdk
git clone -b v2.3.0 $R && pip install ./hitechcloud-sdk/sdk/python
export HITECHCLOUD_TOKEN=hbuat_xxx
# sandbox instead of production:
# export HITECHCLOUD_API_URL=ote
python3 - <<'PY'
from hitechcloud import HiTechCloud
client = HiTechCloud()
print(client.billing.get_balance())
PY
```

## Điều cần biết

- **npm và PyPI chưa đăng.** Node.js cài từ tệp trong bản phát hành, Python cài từ git tag
- **Ngôn ngữ v1 chưa được kiểm.** Không có thử lại, làm mới token hay hai lớp; nên dùng SDK v2
- **Production là thật.** Đặt mua, gia hạn, huỷ tác động tới tài khoản của bạn; hãy thử trên OTE trước

## Xem trước bài giới thiệu

[<img src="images/deck-vi.png" alt="Xem trước bài giới thiệu">](hitechcloud-sdk-vi.pdf)
