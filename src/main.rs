mod server;
use asterism::{Collection, Coverage, Embedder, Library, Mode, Query, Scope};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Scholarly search with verifiable citations")]
struct Cli {
    #[arg(long, global = true, default_value = "indexes")]
    index_dir: PathBuf,
    /// Use the configured remote embedding service for this command.
    #[arg(long, global = true)]
    embed: bool,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Build and publish a collection from JSON or a built Astrmira checkout.
    Index { source: PathBuf },
    /// Write portable collection JSON to stdout without publishing an index.
    Export { source: PathBuf },
    /// Run a read-only HTTP service with the embedded web interface.
    Serve {
        #[arg(long, default_value = "127.0.0.1:7310")]
        bind: std::net::SocketAddr,
        #[arg(long)]
        api_only: bool,
    },
    /// Search by text, or omit text to browse the collection.
    Search {
        #[arg(default_value = "")]
        q: String,
        #[arg(long, value_enum, default_value = "all")]
        scope: Scope,
        #[arg(long, value_enum)]
        kind: Option<Coverage>,
        #[arg(long, value_enum, default_value = "auto")]
        mode: Mode,
        #[arg(long, default_value_t = 12)]
        limit: usize,
        #[arg(long, default_value_t = 0)]
        offset: usize,
    },
    /// Look up a passage in its original revision.
    Cite { id: String },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let provider = cli.embed.then(Embedder::from_env).transpose()?;
    let dir = &cli.index_dir;
    let result = match cli.command {
        Command::Export { source } => {
            let collection = Collection::read(&source)?;
            collection.validate()?;
            serde_json::to_string_pretty(&collection)?
        }
        Command::Index { source } => {
            let library = Library::publish(dir, Collection::read(&source)?, provider)?;
            serde_json::to_string_pretty(&library.info())?
        }
        Command::Serve { bind, api_only } => {
            return server::serve(Library::open(dir, provider)?, bind, api_only);
        }
        Command::Search {
            q,
            scope,
            kind,
            mode,
            limit,
            offset,
        } => {
            let library = Library::open(dir, provider)?;
            serde_json::to_string_pretty(&library.search(&Query {
                q,
                scope,
                kind,
                mode,
                limit,
                offset,
            })?)?
        }
        Command::Cite { id } => {
            let item = Library::open(dir, None)?
                .resolve(&id)?
                .ok_or_else(|| anyhow::anyhow!("Unknown citation"))?;
            serde_json::to_string_pretty(&item)?
        }
    };
    println!("{result}");
    Ok(())
}
