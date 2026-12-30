<p align="center"><img src="images/banner-en.png" alt="HiTechCloud User API SDK"></p>

# HiTechCloud User API SDK: showcase

**English** · [Tiếng Việt](SHOWCASE.vi.md) · [Back to README](../../README.md)

Services, domains, DNS, billing and tickets of your HiTechCloud account in eleven languages.

Download: [PowerPoint](hitechcloud-sdk-en.pptx) · [PDF](hitechcloud-sdk-en.pdf)

## Work with your account from code

| Before | With this project |
| --- | --- |
| Routine changes mean clicking through the portal | Script services, DNS records and tickets |
| Login, token refresh and two-factor code by hand | Handled by the client |
| Testing means touching real services | The ote preset uses a sandbox |

## What the v2 SDKs share

<img src="images/features-en.png" alt="Three ways to sign in; Bounded retries; Typed errors; Pagination; OTE sandbox; Checked paths">

## From token to result

<img src="images/flow-en.png" alt="Create a token → Set the environment → Call a group → Handle errors">

## What is in the repository

| Part | What it does |
| --- | --- |
| sdk/ (v2) | Python, Node.js, PHP, Go, Ruby, Java, C#, Kotlin, Swift, Rust, Dart |
| sdk/ (v1) | R, Julia, Shell, PowerShell, C and others; not tested in CI |
| openapi.json, spec/ | Copy of the production specification |
| docs/, examples/ | Guides in two languages and runnable examples |
| tools/ | Checks that every SDK call exists in the specification |

## First request

1. Create a personal access token, or use the OTE demo account
2. Install the SDK of your language
3. Read your balance or your list of services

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

## Good to know

- **npm and PyPI are not published yet.** Node.js installs from the release file, Python from the git tag
- **v1 languages are untested.** They have no retry, token refresh or two-factor support; prefer a v2 SDK
- **Production is real.** Orders, renewals and cancellations act on your account; try them on OTE first

## Deck preview

[<img src="images/deck-en.png" alt="Deck preview">](hitechcloud-sdk-en.pdf)
