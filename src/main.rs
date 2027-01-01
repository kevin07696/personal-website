mod adapter;
mod assets;
mod demos;
mod domain;
mod handler;
mod library;
mod page;
mod port;
mod router;
mod season;
mod service;
mod side;

use std::path::PathBuf;
use std::sync::Arc;

use adapter::{MarkdownBlogPostRepository, MarkdownProjectRepository};
use clap::{Parser, Subcommand};
use handler::AppState;
use port::ContentWriter;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(short, long, default_value = "3000")]
    port: u16,
}

#[derive(Subcommand)]
enum Commands {
    /// Create new content
    Create {
        #[command(subcommand)]
        content: ContentType,
    },
    Update {
        #[command(subcommand)]
        content: ContentType,
    },
}

#[derive(Subcommand)]
enum ContentType {
    /// Create a new blog post
    Blogpost {
        /// URL-friendly slug (e.g. "my-first-post")
        slug: String,
    },
    /// Create a new project
    Project {
        /// URL-friendly slug (e.g. "my-project")
        slug: String,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let blog_repo = MarkdownBlogPostRepository::new(PathBuf::from("content/blog"));
    let project_repo = MarkdownProjectRepository::new(PathBuf::from("content/projects"));

    match cli.command {
        Some(Commands::Create { content }) => match content {
            ContentType::Blogpost { slug } => match blog_repo.create(&slug) {
                Ok(()) => println!("Created blog post: content/blog/*_{slug}.md"),
                Err(e) => eprintln!("Error: {e}"),
            },
            ContentType::Project { slug } => match project_repo.create(&slug) {
                Ok(()) => println!("Created project: content/projects/*_{slug}.md"),
                Err(e) => eprintln!("Error: {e}"),
            },
        },
        Some(Commands::Update { content }) => match content {
            ContentType::Blogpost { slug } => match blog_repo.update_status(&slug) {
                Ok(()) => println!("Updated blogpost status: content/blog/*_{slug}.md"),
                Err(e) => eprintln!("Error: {e}"),
            },
            ContentType::Project { slug } => match project_repo.update_status(&slug) {
                Ok(()) => println!("Updated project status: content/projects/*_{slug}.md"),
                Err(e) => eprintln!("Error: {e}"),
            },
        },
        None => {
            let port = cli.port;
            let state = Arc::new(AppState {
                blog_repo: Box::new(blog_repo),
                project_repo: Box::new(project_repo),
                demos: Arc::new(demos::DemoRegistry::new()),
            });

            let app = router::create_app(state);
            let addr = format!("0.0.0.0:{port}");
            let listener = tokio::net::TcpListener::bind(&addr)
                .await
                .expect("failed to bind tcp listener");

            println!("Listening on http://localhost:{port}");

            axum::serve(listener, app)
                .await
                .expect("failed to start server");
        }
    }
}
