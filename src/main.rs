mod lsp;
mod server;

use anyhow::{Result, anyhow};
use clap::Arg;
use mcpant::backend::BackendServer;
use server::RustAnalyzerMcpServer;
use std::path::{Path, PathBuf};

/// Shown to the client at initialisation and in `server/discover`.
const INSTRUCTIONS: &str = "Rust code intelligence from rust-analyzer: diagnostics, hover, definition, references and completions for a workspace. Positions are 0-based line and character. The first call can be slow while rust-analyzer loads the project.";

// CLI argument parsing
#[derive(Debug)]
struct CliArgs {
    workspace_root: PathBuf,
}

fn parse_args() -> CliArgs {
    let app = clap::Command::new("rust-analyzer-mcp-server")
        .version(env!("CARGO_PKG_VERSION"))
        .about("🦀 MCP Server for rust-analyzer integration")
        .author("CireSnave")
        .arg(
            Arg::new("workspace")
                .help("Workspace root directory")
                .value_name("WORKSPACE")
                .index(1),
        );

    let matches = app.get_matches();

    let workspace_root = if let Some(workspace) = matches.get_one::<String>("workspace") {
        PathBuf::from(workspace)
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    };

    CliArgs { workspace_root }
}

fn print_startup_banner(workspace_root: &Path) {
    eprintln!();
    eprintln!("╔══════════════════════════════════════════════════════════════╗");
    eprintln!(
        "║  🦀 Rust Analyzer MCP Server v{:<10}                      ║",
        env!("CARGO_PKG_VERSION")
    );
    eprintln!("╚══════════════════════════════════════════════════════════════╝");
    eprintln!();
    eprintln!(
        "🚀 Starting MCP server for workspace: {}",
        workspace_root.display()
    );
    eprintln!();
    eprintln!("🛠️  Available Tools:");
    eprintln!("  📊 get_diagnostics     Get diagnostics for a Rust file");
    eprintln!("  💡 get_hover_info       Get hover information for a symbol");
    eprintln!("  🎯 goto_definition      Go to definition of a symbol");
    eprintln!("  🔍 find_references      Find all references to a symbol");
    eprintln!("  ✨ get_completions      Get code completions");
    eprintln!("  🔬 analyze_workspace    Analyze the entire workspace");
    eprintln!();
    eprintln!("📡 MCP Protocol: Ready for client connections");
    eprintln!("💻 Listening on stdin/stdout for MCP requests...");
    eprintln!();
}

fn print_initialization_error(error: &anyhow::Error) {
    eprintln!("⚠️  Warning: Failed to initialize rust-analyzer");
    eprintln!("   Error: {}", error);
    eprintln!("   The MCP server will run with limited functionality");
    eprintln!("   Please ensure rust-analyzer is installed and accessible");
    eprintln!();
}

// Main function to run the MCP server
#[tokio::main]
async fn main() -> Result<()> {
    let args = parse_args();
    let workspace_root = args.workspace_root;

    // Print startup banner
    print_startup_banner(&workspace_root);

    let server = RustAnalyzerMcpServer::new();

    // Initialize rust-analyzer
    if let Err(e) = server
        .initialize_rust_analyzer(workspace_root.clone())
        .await
    {
        print_initialization_error(&e);
    } else {
        eprintln!("✅ rust-analyzer initialized successfully");
        eprintln!();
    }

    let served = BackendServer::new(server)
        .with_server_info(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
        .with_instructions(INSTRUCTIONS)
        .serve_stdio()
        .await;
    match served {
        // A client may close stdin without ever sending `initialize` (a
        // stateless one always does): that is a normal shutdown.
        Err(e) if !e.to_string().starts_with("connection closed") => Err(anyhow!(e)),
        _ => Ok(()),
    }
}
