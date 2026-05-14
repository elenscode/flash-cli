# Flash CLI PRD

## 1. Overview

Flash CLI is a Rust-based command-line tool that replaces repeated internal API usage with a fast, scriptable, and extensible CLI interface.

The first product goal is to provide a reliable CLI workflow for searching company RAG data through the internal RAGaaS API. The CLI should also define a stable foundation that can later expand into authentication, provider integration, extraction, and other company-specific workflows.

## 2. Problem Statement

Teams currently use multiple company APIs directly, likely through ad hoc scripts, HTTP clients, dashboards, or service-specific tooling. This creates several problems:

- API usage patterns are inconsistent across teams or projects.
- Authentication and provider-specific setup must be repeated.
- Common workflows such as search and extraction are not standardized.
- API responses may require manual post-processing before they are useful.
- Automation is harder because each API has a different access pattern.

Flash CLI should provide one consistent local interface for these workflows.

## 3. Goals

- Provide a fast Rust CLI for invoking company API workflows.
- Support a modular command structure so new features can be added without redesigning the CLI.
- Centralize authentication handling for supported providers.
- Normalize provider configuration and request execution.
- Provide initial feature areas for `auth`, `provider`, `search`, and `extract`.
- Prioritize RAG search through the RAGaaS API for v1.
- Produce output that is useful both for humans and shell automation.
- Keep the initial implementation small enough to validate the architecture before adding many integrations.

## 4. Non-Goals

- Build a graphical user interface.
- Replace every internal API in the first version.
- Implement non-RAGaaS provider-specific business logic before requirements are confirmed.
- Store or transmit secrets in plain text.
- Create a long-running daemon unless a later requirement needs it.
- Introduce plugin/runtime loading before there is a concrete extension need.

## 5. Target Users

- Developers who currently call company APIs manually.
- Non-developer internal users who need repeatable API-driven workflows.
- Automation scripts or scheduled jobs that need stable command output.

## 6. Primary Use Cases

### 6.1 Authenticate once and reuse credentials

A user should be able to authenticate with a supported provider and reuse that credential for later commands.

Example:

```bash
flash auth login <provider>
flash auth status
flash auth logout <provider>
```

### 6.2 Configure and inspect providers

A user should be able to list available providers and inspect the currently configured provider state.

Example:

```bash
flash provider list
flash provider show <provider>
```

### 6.3 Search RAG data through RAGaaS

A user should be able to search RAG data through the internal RAGaaS API. RAGaaS is the first provider for v1.

Example:

```bash
flash search --index <index> "query text"
flash search --provider ragaas --index <index> --top-k 10 "query text"
```

### 6.4 Extract or download provider data

A user should be able to query and download provider data. Extract behavior can differ by data type because different data types may require different provider endpoints.

Example:

```bash
flash extract --provider <provider> --id <resource-id>
flash extract --provider <provider> --id <resource-id> --download
```

## 7. Functional Requirements

### 7.1 CLI Command Structure

- The CLI must expose top-level commands for major feature groups.
- Initial command groups should include:
  - `auth`
  - `provider`
  - `search`
  - `extract`
- Each command must provide useful `--help` output.
- Commands must return non-zero exit codes on failure.
- Commands must produce predictable output suitable for shell usage.

### 7.2 Authentication

- The CLI must support provider-specific authentication flows.
- The CLI must support multiple authentication methods across providers.
- Required authentication methods include LDAP, API key, and OAuth.
- RAGaaS v1 authentication must use API key authentication.
- RAGaaS v1 requests should send the API key using the `x-api-key` header unless the real API specification requires a different header.
- RAGaaS API key credentials must be read from an internal credential file managed by the CLI.
- Credential data should be separated from general provider configuration.
- The internal credential file must be encrypted.
- On Linux, the credential file must be stored under `~/.config/flash/credential`.
- On Windows, the credential file must be stored under `%APPDATA%\flash\credential`.
- The CLI must provide a way to check authentication status.
- The CLI must provide a way to remove stored credentials.
- Credentials must not be printed in logs or command output.

### 7.3 Provider Management

- The CLI must define a provider abstraction so integrations can share common behavior.
- A provider should represent one API system, one API family, or one endpoint group with distinct authentication/configuration requirements.
- The CLI must allow users to list supported providers.
- Provider configuration should be separated from command implementation.
- The initial v1 provider is RAGaaS.
- RAGaaS is an internal network API.
- The RAGaaS endpoint URL is fixed for v1.
- The temporary v1 RAGaaS endpoint URL is `https://ragaas.internal/api/v1/search`.
- Provider configuration should support endpoint differences across search and extract workflows.

### 7.4 Search

- The CLI must support search queries against RAGaaS in v1.
- The CLI should allow provider selection so later providers can reuse the same command shape.
- Search results must support at least one machine-readable output format.
- Search behavior should be provider-specific behind a common command interface.
- RAGaaS search must require `query` and `index`.
- RAGaaS search must support `top-k` with a default value of `5` when omitted.
- RAGaaS search results must include `title`, `content`, and `score`.
- RAGaaS search must return a JSON array by default.
- Filters, pagination behavior, and detailed ranking behavior are TBD.

### 7.5 Extract

- The CLI must support querying and downloading data from a selected provider resource.
- Extract output must support at least one machine-readable output format.
- Extract commands should be usable in scripts.
- Extract implementations may use different endpoints depending on data type.
- Supported resource types, download behavior, and extraction formats are TBD.

### 7.6 Configuration

- The CLI should support persistent local configuration.
- Configuration should include default provider settings when needed.
- Configuration should reference general settings, while API key credentials should be managed in a separate internal credential file.
- Configuration file location and format are TBD.
- Internal credential file format is TBD.
- Environment variables may override configuration where appropriate.

### 7.7 Output Formats

- The CLI must use JSON as the default output format for v1.
- The CLI may later support human-readable table output as an option.
- Additional formats such as YAML, table, CSV, or plain text are TBD.

### 7.8 Errors and Diagnostics

- Error messages must explain what failed and what the user can do next when possible.
- The CLI must distinguish authentication errors, configuration errors, provider/API errors, and usage errors.
- Verbose or debug logging should be available without exposing secrets.

## 8. Non-Functional Requirements

### 8.1 Performance

- Startup time should be fast enough for frequent shell usage.
- Commands should avoid unnecessary network calls.
- Large result sets should be handled without excessive memory usage.

### 8.2 Security

- Secrets must not be stored in plain text unless explicitly accepted as a temporary development-only mode.
- Secrets must not appear in logs, panic output, or structured command output.
- Provider requests should use HTTPS.

### 8.3 Extensibility

- Adding a new provider should require minimal changes outside the provider module.
- Adding a new command group should not require redesigning existing commands.
- Shared concerns such as auth, config, output formatting, and error handling should be reusable.

### 8.4 Reliability

- Provider/API failures should produce clear errors and stable exit codes.
- Commands should handle timeouts.
- Retry behavior is TBD and should be conservative by default.

### 8.5 Portability

- The CLI must support Windows and Linux.
- macOS support is not required for v1 unless later requested.

## 9. Suggested Initial Milestones

### Milestone 1: CLI Foundation

- Define command structure.
- Add basic help output.
- Add shared error handling.
- Add JSON output as the default format.
- Add placeholder provider registry.

### Milestone 2: Auth and Configuration

- Define credential storage strategy.
- Add `auth login`, `auth status`, and `auth logout`.
- Support API key authentication for RAGaaS.
- Add internal credential file handling for RAGaaS API keys.
- Add local configuration loading.
- Add default provider handling if needed.

### Milestone 3: RAGaaS Search Integration

- Implement the RAGaaS provider.
- Validate request execution, auth, errors, and JSON output.
- Add RAG search with required `query` and `index` inputs.
- Add optional `top-k` input with a default value of `5`.
- Return a JSON array containing `title`, `content`, and `score`.

### Milestone 4: Workflow Expansion

- Add RAGaaS extract/download workflows.
- Add additional providers or command groups based on real usage.
- Add tests around provider behavior and CLI output contracts.
- Refine documentation and examples.

## 10. Open Questions

These questions must be answered before implementation details are finalized.

1. Which encryption strategy should protect the credential file on Windows and Linux?
2. Does RAGaaS search require pagination, streaming, or a maximum result limit?
3. Are filters, metadata, or user scope needed after v1?
4. What does `extract` need to produce for the first data type: raw API response, selected fields, files, normalized records, summaries, or transformed data?
5. Which extract/download data type should be supported first?
6. Should commands be interactive, non-interactive, or support both modes?
7. Should the CLI support automated execution from the beginning, such as GitHub Actions, Jenkins, GitLab CI, or scheduled server jobs?
8. Are API rate limits, pagination, retries, or request timeouts already defined by RAGaaS?
9. Should the CLI maintain local cache data?
10. Are audit logs or command history required for company compliance?
11. Should provider integrations be compiled into the binary, configured at runtime, or eventually loaded as plugins?
12. What name should the executable use: `flash`, `flash-cli`, or another internal name?

## 11. Assumptions For Now

- The project will start as a single Rust binary.
- RAGaaS is the first v1 provider.
- RAGaaS is an internal network API.
- The RAGaaS endpoint URL is fixed for v1.
- The temporary v1 RAGaaS endpoint URL is `https://ragaas.internal/api/v1/search`.
- RAG search is the first critical workflow.
- RAGaaS v1 authentication uses API key authentication.
- RAGaaS v1 API key header is assumed to be `x-api-key`.
- RAGaaS API keys are read from an internal credential file managed by the CLI.
- RAGaaS credential files are encrypted.
- Linux credential path is `~/.config/flash/credential`.
- Windows credential path is `%APPDATA%\flash\credential`.
- RAGaaS search requires `query` and `index`.
- RAGaaS search supports optional `top-k` with a default value of `5`.
- RAGaaS search returns `title`, `content`, and `score`.
- Provider integrations will be compiled into the binary initially.
- JSON array output is the default v1 output format.
- Human-readable output may be added later for local usage, especially for non-developer users.
- The first implementation should validate RAGaaS search before generalizing too much.
- Secure credential storage is required before real production API usage.
- Windows and Linux are required platforms for v1.
