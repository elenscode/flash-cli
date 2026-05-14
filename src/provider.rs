use anyhow::{Result, bail};
use serde_json::json;

use crate::cli::{ProviderCommand, ProviderSubcommand};

pub const RAGAAS_PROVIDER: &str = "ragaas";
pub const RAGAAS_SEARCH_ENDPOINT: &str = "https://ragaas.internal/api/v1/search";
pub const RAGAAS_API_KEY_HEADER: &str = "x-api-key";
pub const DEFAULT_TOP_K: u32 = 5;

pub fn handle(command: ProviderCommand) -> Result<()> {
    match command.command {
        ProviderSubcommand::List => {
            println!(
                "{}",
                serde_json::to_string(&json!([
                    {
                        "name": RAGAAS_PROVIDER,
                        "auth": "api_key",
                        "api_key_header": RAGAAS_API_KEY_HEADER,
                        "endpoint": RAGAAS_SEARCH_ENDPOINT
                    }
                ]))?
            );
        }
        ProviderSubcommand::Show { provider } => {
            ensure_ragaas_provider(&provider)?;
            println!(
                "{}",
                serde_json::to_string(&json!({
                    "name": RAGAAS_PROVIDER,
                    "auth": "api_key",
                    "api_key_header": RAGAAS_API_KEY_HEADER,
                    "endpoint": RAGAAS_SEARCH_ENDPOINT,
                    "search": {
                        "required": ["query", "index"],
                        "optional": {
                            "top-k": DEFAULT_TOP_K
                        },
                        "output": ["title", "content", "score"]
                    }
                }))?
            );
        }
    }

    Ok(())
}

pub fn ensure_ragaas_provider(provider: &str) -> Result<()> {
    if provider.eq_ignore_ascii_case(RAGAAS_PROVIDER) {
        Ok(())
    } else {
        bail!("unsupported provider '{provider}'; only '{RAGAAS_PROVIDER}' is available in v1");
    }
}
