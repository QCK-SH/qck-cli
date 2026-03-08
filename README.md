# QCK CLI

Command-line interface for [QCK Cloud](https://qck.sh) — manage links, analytics, domains, and webhooks from your terminal.

## Install

```bash
cargo install --path .
```

## Quick Start

```bash
# Interactive setup (environment, API key, output format)
qck init

# Or configure manually
qck auth login
qck config set defaults.base_url https://qck.sh/public-api/v1
```

## Usage

Every command works three ways:

```bash
# 1. Fully interactive — just run qck
qck

# 2. Subcommand interactive — prompts for missing args
qck links create

# 3. Direct — all args provided, no prompts
qck links create https://example.com --alias mylink
```

### Links

```bash
qck links list                              # List all links
qck links list --search "example"           # Search links
qck links create https://example.com        # Create (prompts for optional fields)
qck links create https://example.com \
  --alias mylink --tags "blog,launch"       # Create with options
qck links get <id>                          # Get link details
qck links update <id> --url https://new.com # Update a link
qck links delete <id>                       # Delete (with confirmation)
qck links delete <id> --force               # Delete without confirmation
qck links stats <id>                        # View click statistics
qck links bulk links.csv                    # Bulk import from CSV
```

**CSV format:** `url,alias,tags` (header row required)

### Analytics

```bash
qck analytics summary                       # Account-wide summary
qck analytics timeseries --days 7           # Click timeseries
qck analytics geo --days 30                 # Geographic breakdown
qck analytics devices                       # Device/browser/OS stats
qck analytics referrers                     # Top referrers
qck analytics hourly                        # Hourly distribution
```

All analytics commands support `--start-date`, `--end-date`, `--bot-filter`, and `--domain` flags.

### Domains

```bash
qck domains list --org-id <uuid>            # List custom domains
```

### Webhooks

```bash
qck webhooks list                           # List endpoints
qck webhooks create https://hook.example.com \
  --events "click,create"                   # Create webhook
qck webhooks get <id>                       # Get details
qck webhooks update <id> --active false     # Disable webhook
qck webhooks delete <id>                    # Delete webhook
qck webhooks deliveries <id>               # View delivery history
qck webhooks test <id>                      # Send test event
```

### Auth

```bash
qck auth login                              # Set API key (hidden input)
qck auth status                             # Show current auth status
qck auth logout                             # Remove stored API key
```

### Config

```bash
qck config set defaults.base_url <url>      # Set base URL
qck config set defaults.output json         # Default to JSON output
qck config get defaults.base_url            # Read a config value
qck config path                             # Show config file location
```

### Shell Completions

```bash
qck completions bash >> ~/.bashrc
qck completions zsh >> ~/.zshrc
qck completions fish > ~/.config/fish/completions/qck.fish
```

## JSON Mode

Add `--json` to any command for machine-readable output. In JSON mode, interactive prompts are disabled — all required arguments must be provided as flags.

```bash
qck --json links list | jq '.[] | .short_code'
qck --json links create https://example.com --alias mylink
qck --json links delete <id> --force
```

## Configuration

Config stored at `~/.config/qck/config.toml` (permissions: 0600).

**API key resolution order:**
1. `--api-key` flag
2. `QCK_API_KEY` environment variable
3. Config file

**Base URL resolution order:**
1. `--base-url` flag
2. `QCK_BASE_URL` environment variable
3. Config file (default: `https://qck.sh/public-api/v1`)

### Environments

| Environment | Base URL |
|-------------|----------|
| Production  | `https://qck.sh/public-api/v1` |
| Staging     | `https://s.qck.sh/public-api/v1` |
| Local       | `http://localhost:10110/public-api/v1` |

## Exit Codes

| Code | Meaning |
|------|---------|
| 0    | Success |
| 1    | User error (auth, validation, invalid URL) |
| 2    | API error (server returned error) |
| 3    | Network error (connection failed, timeout) |
| 4    | Config error |
| 5    | File/CSV error |
| 6    | JSON parse error |
