# envdiff

Compare .env files across environments. Spot missing vars, different values, and dangerous defaults before they hit production.

## Installation

```bash
cargo install envdiff
```

## Quick Start

```bash
# Compare two env files
envdiff .env .env.prod

# Lint a single file for issues
envdiff lint .env

# Generate a safe .env.example
envdiff template .env > .env.example

# Check required variables exist
envdiff check .env --required DATABASE_URL,API_KEY
```

## Commands

### Compare

Compare two or more .env files:

```bash
envdiff .env .env.prod
envdiff .env .env.staging .env.prod  # Matrix view for 3+ files
```

Options:
- `--all` - Include matching variables in output
- `--mask-values` - Hide actual values (`[MASKED - N chars]`)
- `--ignore <patterns>` - Skip variables matching patterns (comma-separated globs)
- `--json` - Output as JSON
- `--markdown` - Output as Markdown
- `--ci` - Machine-friendly output
- `--quiet` - No output, exit code only

### Lint

Static analysis for security and configuration issues:

```bash
envdiff lint .env
envdiff lint .env --config .envdiff.toml
```

Detects:
- Hardcoded secrets (high entropy values in secret-named vars)
- Private keys (`-----BEGIN` patterns)
- AWS/GCP/Azure credentials
- Unquoted values with spaces
- Duplicate variables
- Inconsistent boolean formats
- URLs missing protocol

### Template

Generate a safe `.env.example` with placeholder values:

```bash
envdiff template .env > .env.example
envdiff template .env --comments --sort
```

Options:
- `--comments` - Add auto-generated descriptions
- `--sort` - Sort alphabetically
- `--group` - Group by prefix (DB_, API_, etc.)

### Check

Verify required variables exist:

```bash
envdiff check .env --required DATABASE_URL,API_KEY,SECRET_KEY
envdiff check .env --required-file .env.required
```

## Configuration

Create `.envdiff.toml`:

```toml
[lint]
check_secrets = true
check_quotes = true
check_duplicates = true
check_empty = false
check_types = true

# Custom secret patterns
secret_patterns = ["MY_CUSTOM_SECRET", "*_APIKEY"]

# Allow these to be empty
allow_empty = ["OPTIONAL_VAR", "DEBUG"]

# Entropy threshold for secret detection
entropy_threshold = 3.5
```

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success (files match / lint passes / check passes) |
| 1 | Differences found / lint failures / check failures |
| 2 | File not found or parse error |

## License

MIT
