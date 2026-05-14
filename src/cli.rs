use clap::{Args, Parser, Subcommand};

use crate::provider::{DEFAULT_TOP_K, RAGAAS_PROVIDER};

#[derive(Parser)]
#[command(name = "flash")]
#[command(version)]
#[command(about = "Internal API CLI for RAGaaS search workflows")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Auth(AuthCommand),
    Provider(ProviderCommand),
    Search(SearchArgs),
    Extract(ExtractArgs),
}

#[derive(Args)]
pub struct AuthCommand {
    #[command(subcommand)]
    pub command: AuthSubcommand,
}

#[derive(Subcommand)]
pub enum AuthSubcommand {
    Login(AuthLoginArgs),
    Status(AuthProviderArgs),
    Logout(AuthProviderArgs),
}

#[derive(Args)]
pub struct AuthLoginArgs {
    #[arg(default_value = RAGAAS_PROVIDER)]
    pub provider: String,

    #[arg(long)]
    pub api_key: Option<String>,
}

#[derive(Args)]
pub struct AuthProviderArgs {
    #[arg(default_value = RAGAAS_PROVIDER)]
    pub provider: String,
}

#[derive(Args)]
pub struct ProviderCommand {
    #[command(subcommand)]
    pub command: ProviderSubcommand,
}

#[derive(Subcommand)]
pub enum ProviderSubcommand {
    List,
    Show { provider: String },
}

#[derive(Args)]
pub struct SearchArgs {
    pub query: String,

    #[arg(long, default_value = RAGAAS_PROVIDER)]
    pub provider: String,

    #[arg(long)]
    pub index: String,

    #[arg(long = "top-k", default_value_t = DEFAULT_TOP_K)]
    pub top_k: u32,
}

#[derive(Args)]
pub struct ExtractArgs {
    #[arg(long, default_value = RAGAAS_PROVIDER)]
    pub provider: String,

    #[arg(long)]
    pub id: Option<String>,

    #[arg(long)]
    pub download: bool,
}
