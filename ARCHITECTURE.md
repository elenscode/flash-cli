# Flash CLI Architecture

This document describes the current Rust module structure for the Flash CLI.

The code intentionally keeps the architecture small. Each module owns one clear responsibility, and `main.rs` only dispatches parsed commands to the matching handler.

## Module Tree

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

## Command Flow

```text
main.rs
  `-- Cli::parse()
      `-- Command
          |-- Auth     -> auth::handle()
          |-- Provider -> provider::handle()
          |-- Search   -> search::handle()
          `-- Extract  -> extract::handle()
```

## Module Responsibilities

### `main.rs`

- Defines the binary entrypoint.
- Parses CLI arguments using `Cli::parse()`.
- Routes each top-level command to the matching module.
- Owns process-level error printing and non-zero exit behavior.

### `cli.rs`

- Defines all CLI command shapes using `clap`.
- Contains argument structs for:
  - `auth`
  - `provider`
  - `search`
  - `extract`
- Does not execute business logic.

### `provider.rs`

- Defines v1 RAGaaS provider constants:
  - provider name: `ragaas`
  - endpoint: `https://ragaas.internal/api/v1/search`
  - API key header: `x-api-key`
  - default `top-k`: `5`
- Handles `provider list`.
- Handles `provider show <provider>`.
- Validates that v1 commands only use the supported RAGaaS provider.

### `auth.rs`

- Handles:
  - `auth login`
  - `auth status`
  - `auth logout`
- Prompts for a RAGaaS API key when `--api-key` is not provided.
- Delegates encrypted credential persistence to `credential.rs`.

### `credential.rs`

- Stores and loads the encrypted internal credential file.
- Resolves credential paths:
  - Windows: `%APPDATA%\flash\credential`
  - Linux: `~/.config/flash/credential`
- Uses Argon2id key derivation and AES-256-GCM encryption.
- Reads the credential password from `FLASH_CREDENTIAL_PASSWORD` when set, otherwise prompts interactively.

### `search.rs`

- Handles the v1 RAGaaS search workflow.
- Validates required search inputs:
  - `query`
  - `--index`
  - `--top-k > 0`
- Loads the encrypted credential.
- Sends a POST request to RAGaaS with:
  - `x-api-key` header
  - JSON body containing `query`, `index`, and `top_k`
- Normalizes RAGaaS responses into a JSON array of:
  - `title`
  - `content`
  - `score`

### `extract.rs`

- Keeps the `extract` command visible in the CLI.
- Returns a clear not-implemented error because PRD v1 focuses on search.

## Dependency Direction

```text
main
|-- cli
|-- auth
|   |-- cli
|   |-- credential
|   `-- provider
|-- provider
|   `-- cli
|-- search
|   |-- cli
|   |-- credential
|   `-- provider
`-- extract
    |-- cli
    `-- provider
```

`cli.rs` owns the command types. Feature modules receive those typed args and perform the work. Shared RAGaaS constants and provider validation live in `provider.rs`.

## Current Scope

Implemented:

- CLI command parsing
- RAGaaS provider metadata
- API key credential encryption
- `auth login/status/logout`
- `provider list/show`
- `search` with `query`, `index`, and optional `top-k`
- JSON array output for search results

Deferred:

- Real `extract` workflows
- Multiple providers
- LDAP/OAuth authentication
- Configurable RAGaaS endpoint
- Human-readable table output
