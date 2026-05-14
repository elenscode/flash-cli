# Flash CLI

Flash CLI is a Rust command-line tool for replacing repeated internal API usage with a fast, scriptable interface.

The current v1 scope focuses on searching company RAG data through the internal RAGaaS API.

## Current Scope

Implemented:

- RAGaaS provider metadata
- API key authentication
- Encrypted local credential storage
- `auth login/status/logout`
- `provider list/show`
- `search` with `query`, `index`, and optional `top-k`
- JSON array output containing `title`, `content`, and `score`

Deferred:

- Real `extract` workflows
- Multiple providers
- LDAP/OAuth authentication
- Configurable RAGaaS endpoint
- Human-readable table output

## Requirements

- Rust toolchain with Cargo
- Windows or Linux
- Access to the internal RAGaaS network endpoint

The temporary v1 RAGaaS endpoint is:

```text
https://ragaas.internal/api/v1/search
```

API keys are sent with the `x-api-key` header.

## Build

```bash
cargo build
```

Run without installing:

```bash
cargo run -- --help
```

The binary name is `flash`.

## Quick Start

### 1. Store RAGaaS Credentials

Interactive mode:

```bash
cargo run -- auth login ragaas
```

Non-interactive API key input:

```bash
cargo run -- auth login ragaas --api-key <api-key>
```

The credential file is encrypted. The encryption password is read interactively unless `FLASH_CREDENTIAL_PASSWORD` is set.

```bash
export FLASH_CREDENTIAL_PASSWORD="credential-password"
cargo run -- auth login ragaas --api-key <api-key>
```

PowerShell:

```powershell
$env:FLASH_CREDENTIAL_PASSWORD = "credential-password"
cargo run -- auth login ragaas --api-key <api-key>
```

Credential file locations:

```text
Linux:   ~/.config/flash/credential
Windows: %APPDATA%\flash\credential
```

### 2. Check Auth Status

```bash
cargo run -- auth status ragaas
```

Example output:

```json
{"configured":true,"credential_path":"...","provider":"ragaas"}
```

### 3. Inspect Providers

```bash
cargo run -- provider list
cargo run -- provider show ragaas
```

### 4. Search RAGaaS

`query` and `--index` are required. `--top-k` is optional and defaults to `5`.

```bash
cargo run -- search --index <index> "query text"
cargo run -- search --index <index> --top-k 10 "query text"
```

The output is a JSON array:

```json
[
  {
    "title": "Document title",
    "content": "Matched content",
    "score": 0.92
  }
]
```

## Commands

```text
flash <COMMAND>

Commands:
  auth
  provider
  search
  extract
```

### `auth`

```bash
flash auth login ragaas
flash auth login ragaas --api-key <api-key>
flash auth status ragaas
flash auth logout ragaas
```

### `provider`

```bash
flash provider list
flash provider show ragaas
```

### `search`

```bash
flash search --index <index> "query text"
flash search --index <index> --top-k 10 "query text"
```

### `extract`

`extract` is visible in the CLI but not implemented yet. PRD v1 focuses on search.

```bash
flash extract --provider ragaas --id <resource-id>
```

## Architecture

The code is intentionally modular without introducing a large architecture.

```text
src/
|-- main.rs        # Binary entrypoint and command dispatch
|-- cli.rs         # clap command, subcommand, and argument definitions
|-- auth.rs        # auth login/status/logout command handlers
|-- credential.rs  # encrypted credential file read/write logic
|-- provider.rs    # RAGaaS provider constants and provider commands
|-- search.rs      # RAGaaS search command and response normalization
`-- extract.rs     # extract command placeholder for post-v1 implementation
```

See [ARCHITECTURE.md](ARCHITECTURE.md) for more detail.

## Development

Format:

```bash
cargo fmt
```

Check:

```bash
cargo check
```

Test:

```bash
cargo test
```

## Product Requirements

See [PRD.md](PRD.md) for product goals, functional requirements, non-functional requirements, and deferred questions.

