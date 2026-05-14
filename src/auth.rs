use std::fs;

use anyhow::{Context, Result, bail};
use serde_json::json;

use crate::{
    cli::{AuthCommand, AuthLoginArgs, AuthProviderArgs, AuthSubcommand},
    credential::{StoredCredential, credential_path, save_credential},
    provider::{RAGAAS_PROVIDER, ensure_ragaas_provider},
};

pub fn handle(command: AuthCommand) -> Result<()> {
    match command.command {
        AuthSubcommand::Login(args) => login(args),
        AuthSubcommand::Status(args) => status(args),
        AuthSubcommand::Logout(args) => logout(args),
    }
}

fn login(args: AuthLoginArgs) -> Result<()> {
    ensure_ragaas_provider(&args.provider)?;

    let api_key = match args.api_key {
        Some(api_key) if !api_key.trim().is_empty() => api_key,
        _ => rpassword::prompt_password("RAGaaS API key: ")
            .context("failed to read RAGaaS API key")?,
    };

    if api_key.trim().is_empty() {
        bail!("RAGaaS API key cannot be empty");
    }

    let credential = StoredCredential {
        provider: RAGAAS_PROVIDER.to_string(),
        auth_type: "api_key".to_string(),
        api_key,
    };
    let path = save_credential(&credential)?;

    println!(
        "{}",
        serde_json::to_string(&json!({
            "provider": RAGAAS_PROVIDER,
            "credential_path": path,
            "status": "stored"
        }))?
    );

    Ok(())
}

fn status(args: AuthProviderArgs) -> Result<()> {
    ensure_ragaas_provider(&args.provider)?;
    let path = credential_path()?;

    println!(
        "{}",
        serde_json::to_string(&json!({
            "provider": RAGAAS_PROVIDER,
            "credential_path": path,
            "configured": path.exists()
        }))?
    );

    Ok(())
}

fn logout(args: AuthProviderArgs) -> Result<()> {
    ensure_ragaas_provider(&args.provider)?;
    let path = credential_path()?;
    let removed = if path.exists() {
        fs::remove_file(&path)
            .with_context(|| format!("failed to remove credential file {}", path.display()))?;
        true
    } else {
        false
    };

    println!(
        "{}",
        serde_json::to_string(&json!({
            "provider": RAGAAS_PROVIDER,
            "credential_path": path,
            "removed": removed
        }))?
    );

    Ok(())
}
