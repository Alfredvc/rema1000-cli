<div align="center">

<img src="rema1000.png" alt="rema — CLI for the REMA 1000 API" width="800" />

<br />

**CLI for the REMA 1000 API. Designed for AI agent consumption.**

Single Rust binary. JSON output. Auto token refresh.

[![CI](https://github.com/Alfredvc/rema1000-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/Alfredvc/rema1000-cli/actions/workflows/ci.yml)
[![Release](https://github.com/Alfredvc/rema1000-cli/actions/workflows/release.yml/badge.svg)](https://github.com/Alfredvc/rema1000-cli/releases)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-dea584?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Built for AI Agents](https://img.shields.io/badge/built%20for-AI%20agents-blue?style=flat-square&logo=dependabot)](AGENTS.md)

</div>

---

## Installation

**Install latest release (recommended):**

```bash
curl -sfL https://raw.githubusercontent.com/Alfredvc/rema1000-cli/main/install.sh | bash
```

Installs to `~/.local/bin` by default. Override with `REMA_INSTALL_DIR`:

```bash
curl -sfL https://raw.githubusercontent.com/Alfredvc/rema1000-cli/main/install.sh | REMA_INSTALL_DIR=/usr/local/bin bash
```

**Build from source:**

```bash
cargo install --path .
```

Requires Chrome or Chromium installed for `auth login`.

## Authentication

```bash
rema auth login    # Opens browser for phone auth
rema auth status   # Check login state
rema auth logout   # Delete saved tokens
```

Tokens are saved to `~/.rema1000/tokens.json`. Firebase tokens auto-refresh before expiry.

## Usage

```bash
# App version (no auth required)
rema version

# Customer profile
rema customer get
rema customer minimal
rema customer update --home-store 1011141087892

# Offers and campaigns
rema offers list
rema campaigns list
rema campaigns list --type SP

# Product search
rema articles search "kylling" --rows 10
rema articles image 7057370030369 --output product.webp

# Stores
rema stores get 1011141087892
rema stores search 7033
rema stores hours 3198

# Transactions
rema transactions list

# Shopping lists
rema lists list
rema lists get 29D9D5F0-99C0-4EA4-9452-ED1D5F95AC6C
rema lists create "Groceries" --emoji "🛒" --theme BLUE
rema lists delete 29D9D5F0-99C0-4EA4-9452-ED1D5F95AC6C
rema lists share 29D9D5F0-99C0-4EA4-9452-ED1D5F95AC6C --name "Alfred"

# Shopping list items
rema items add 29D9D5F0-99C0-4EA4-9452-ED1D5F95AC6C "Milk"
rema items add 29D9D5F0-99C0-4EA4-9452-ED1D5F95AC6C "Kyllingfilet" --gtin 7057370030369 --description "1000 G" --store-area 11
rema items update 29D9D5F0-99C0-4EA4-9452-ED1D5F95AC6C ITEM-UUID --state Inactive
rema items delete 29D9D5F0-99C0-4EA4-9452-ED1D5F95AC6C ITEM-UUID
rema items clear 29D9D5F0-99C0-4EA4-9452-ED1D5F95AC6C
rema items activate 29D9D5F0-99C0-4EA4-9452-ED1D5F95AC6C
```

## Global Flags

| Flag | Description |
|------|-------------|
| `--json` | Force compact JSON output |
| `--fields f1,f2` | Filter output to specific fields |

## Agent Skills

Install skills for AI coding agents (Claude Code, Cursor, Gemini CLI, etc.):

```bash
npx skills add Alfredvc/rema1000-cli
```

Available skills:

- **rema-shared** — Authentication, output format, error handling, ID formats
- **rema-shopping** — Shopping list management: create lists, search products, add/manage items
- **rema-discovery** — Browse offers, weekly campaigns, find stores, view transactions

See [AGENTS.md](AGENTS.md) for the agent-specific command reference.

## Output

- Success: JSON to stdout, exit code 0
- Errors: `{"error": "message"}` to stderr, exit code 1
- Binary (images): raw bytes to stdout or `--output <file>`
- TTY: pretty-printed JSON; piped: compact JSON

## Development

```bash
git clone https://github.com/Alfredvc/rema1000-cli.git
cd rema1000-cli
cargo build
```

Install the pre-commit hook to catch issues before pushing:

```bash
cat > .git/hooks/pre-commit << 'EOF'
#!/bin/sh
cargo fmt --check && cargo test 2>&1
EOF
chmod +x .git/hooks/pre-commit
```

### Releasing

Tag a version to trigger the release workflow:

```bash
git tag v0.2.0
git push origin v0.2.0
```

This builds cross-platform binaries (Linux x86_64/aarch64, macOS x86_64/aarch64) and creates a GitHub Release with the assets.
