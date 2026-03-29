mod adapter;
mod domain;
mod handler;
mod port;
mod router;
mod service;

use std::path::PathBuf;
use std::sync::Arc;

use adapter::{MarkdownBlogPostRepository, MarkdownProjectRepository};
use clap::{Parser, Subcommand};
use handler::{AppState, handle_create_blogpost, handle_create_project};

use crate::handler::{handle_update_blogpost_status, handle_update_project_status};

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

    match cli.command {
        Some(Commands::Create { content }) => match content {
            ContentType::Blogpost { slug } => handle_create_blogpost(&slug),
            ContentType::Project { slug } => handle_create_project(&slug),
        },
        Some(Commands::Update { content }) => match content {
            ContentType::Blogpost { slug } => handle_update_blogpost_status(&slug),
            ContentType::Project { slug } => handle_update_project_status(&slug),
        },
        None => {
            let port = cli.port;
            let blog_repo = MarkdownBlogPostRepository::new(PathBuf::from("content/blog"));
            let project_repo = MarkdownProjectRepository::new(PathBuf::from("content/projects"));

            let state = Arc::new(AppState {
                blog_repo: Box::new(blog_repo),
                project_repo: Box::new(project_repo),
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
