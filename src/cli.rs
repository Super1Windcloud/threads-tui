use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = env!("CARGO_BIN_NAME"))]
#[command(about = "Browse your Threads posts interactively or run a command")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Config directory path
    #[arg(long, global = true)]
    pub config_dir: Option<String>,

    /// Enable verbose output
    #[arg(long, global = true)]
    pub verbose: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Authentication management
    Auth {
        #[command(subcommand)]
        action: AuthAction,
    },
    /// Publish a draft post
    Publish {
        /// Draft file path
        file: String,
        /// Skip confirmation prompt
        #[arg(long)]
        yes: bool,
        /// Preview without publishing
        #[arg(long)]
        dry_run: bool,
    },
    /// Publish a multi-post thread
    Thread {
        /// Thread file path (posts separated by ---)
        file: String,
        /// Skip confirmation prompt
        #[arg(long)]
        yes: bool,
        /// Preview without publishing
        #[arg(long)]
        dry_run: bool,
    },
    /// Draft management
    Draft {
        #[command(subcommand)]
        action: DraftAction,
    },
    /// List and inspect posts
    Posts {
        #[command(subcommand)]
        action: PostsAction,
    },
    /// Show profile information
    Profile,
    /// Show post insights
    Insights {
        /// Post media ID
        id: String,
    },
    /// Schedule a post for future publishing
    Schedule {
        /// Draft file path
        file: String,
        /// Schedule time (YYYY-MM-DD HH:MM:SS)
        datetime: String,
    },
    /// Set up local CA for automatic OAuth login
    Setup,
    /// Check for updates and upgrade threads
    Update,
}

#[derive(Subcommand)]
pub enum AuthAction {
    /// Login via OAuth
    Login,
    /// Logout and clear tokens
    Logout,
    /// Show authentication status
    Status,
}

#[derive(Subcommand)]
pub enum DraftAction {
    /// Create a new draft
    New {
        /// Optional draft title
        title: Option<String>,
    },
    /// List all drafts
    List,
    /// Delete a draft
    Delete {
        /// Draft filename
        file: String,
    },
}

#[derive(Subcommand)]
pub enum PostsAction {
    /// List recent posts
    List {
        /// Number of posts to show
        #[arg(long, default_value = "5")]
        limit: u32,
        /// Filter posts since date (YYYY-MM-DD)
        #[arg(long)]
        since: Option<String>,
    },
    /// Get a specific post
    Get {
        /// Post ID or URL
        id: String,
    },
    /// Fetch replies to a post
    Replies {
        /// Post media ID
        id: String,
        /// Number of replies to show
        #[arg(long, default_value = "10")]
        limit: u32,
    },
}
