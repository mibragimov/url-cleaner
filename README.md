# URL Cleaner

Strip tracking parameters from URLs.

## What it does

Removes common tracking parameters:
- UTM params (utm_source, utm_medium, etc.)
- Facebook (fbclid)
- Google (gclid, gclsrc)
- Microsoft (msclkid)
- Twitter (twclid)
- And many more

## Install

```bash
cargo build --release
```

## Usage

```bash
# Basic
./target/release/url-cleaner "https://example.com?utm_source=twitter&fbclid=abc123"

# JSON output
./target/release/url-cleaner "https://example.com?utm_source=twitter" --format json

# Verbose
./target/release/url-cleaner "https://example.com?utm_source=twitter" --format verbose

# Custom params
./target/release/url-cleaner "https://example.com?foo=bar&custom=123" --remove custom
```

## Build

```bash
cargo build --release
```
