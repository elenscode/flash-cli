use anyhow::{Result, bail};

use crate::{cli::ExtractArgs, provider::ensure_ragaas_provider};

pub fn handle(args: ExtractArgs) -> Result<()> {
    ensure_ragaas_provider(&args.provider)?;

    let action = if args.download { "download" } else { "extract" };
    let id_hint = args
        .id
        .as_deref()
        .map(|id| format!(" for id '{id}'"))
        .unwrap_or_default();

    bail!("RAGaaS {action}{id_hint} is not implemented yet; PRD v1 focuses on search");
}
