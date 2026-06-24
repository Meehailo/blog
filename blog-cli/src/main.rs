use std::{fs, path::PathBuf};

use anyhow::Context;
use blog_client::{BlogClient, Transport};
use clap::{Parser, Subcommand};

const DEFAULT_HTTP_SERVER: &str = "http://localhost:8080";
const DEFAULT_GRPC_SERVER: &str = "http://localhost:50051";
const TOKEN_FILE_NAME: &str = ".blog_token";

#[derive(Debug, Parser)]
#[command(name = "blog-cli")]
#[command(about = "CLI-клиент для учебного Rust Blog проекта")]
struct Cli {
    #[arg(long, global = true, help = "Использовать gRPC вместо HTTP")]
    grpc: bool,

    #[arg(long, global = true, help = "Адрес сервера")]
    server: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Register {
        #[arg(long)]
        username: String,
        #[arg(long)]
        email: String,
        #[arg(long)]
        password: String,
    },
    Login {
        #[arg(long)]
        username: String,
        #[arg(long)]
        password: String,
    },
    Create {
        #[arg(long)]
        title: String,
        #[arg(long)]
        content: String,
    },
    Get {
        #[arg(long = "id")]
        post_id: i64,
    },
    Update {
        #[arg(long = "id")]
        post_id: i64,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        content: Option<String>,
    },
    Delete {
        #[arg(long = "id")]
        post_id: i64,
    },
    List {
        #[arg(long, default_value_t = 10)]
        limit: i64,
        #[arg(long, default_value_t = 0)]
        offset: i64,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let transport = build_transport(cli.grpc, cli.server);
    let mut blog_client = BlogClient::new(transport).await?;

    if let Some(token) = read_saved_token()? {
        blog_client.set_token(token);
    }

    match cli.command {
        Commands::Register {
            username,
            email,
            password,
        } => {
            let response = blog_client.register(&username, &email, &password).await?;
            save_token(&response.token)?;
            print_json(&response)?;
        }
        Commands::Login { username, password } => {
            let response = blog_client.login(&username, &password).await?;
            save_token(&response.token)?;
            print_json(&response)?;
        }
        Commands::Create { title, content } => {
            let post = blog_client.create_post(&title, &content).await?;
            print_json(&post)?;
        }
        Commands::Get { post_id } => {
            let post = blog_client.get_post(post_id).await?;
            print_json(&post)?;
        }
        Commands::Update {
            post_id,
            title,
            content,
        } => {
            let existing_post = blog_client.get_post(post_id).await?;
            let updated_title = title.unwrap_or(existing_post.title);
            let updated_content = content.unwrap_or(existing_post.content);
            let post = blog_client
                .update_post(post_id, &updated_title, &updated_content)
                .await?;
            print_json(&post)?;
        }
        Commands::Delete { post_id } => {
            blog_client.delete_post(post_id).await?;
            println!("post {post_id} deleted");
        }
        Commands::List { limit, offset } => {
            let response = blog_client.list_posts(limit, offset).await?;
            print_json(&response)?;
        }
    }

    Ok(())
}

fn build_transport(use_grpc: bool, server: Option<String>) -> Transport {
    if use_grpc {
        Transport::Grpc(server.unwrap_or_else(|| DEFAULT_GRPC_SERVER.to_string()))
    } else {
        Transport::Http(server.unwrap_or_else(|| DEFAULT_HTTP_SERVER.to_string()))
    }
}

fn token_file_path() -> PathBuf {
    PathBuf::from(TOKEN_FILE_NAME)
}

fn read_saved_token() -> anyhow::Result<Option<String>> {
    let path = token_file_path();

    if !path.exists() {
        return Ok(None);
    }

    let token = fs::read_to_string(&path)
        .with_context(|| format!("failed to read token from {}", path.display()))?
        .trim()
        .to_string();

    if token.is_empty() {
        Ok(None)
    } else {
        Ok(Some(token))
    }
}

fn save_token(token: &str) -> anyhow::Result<()> {
    fs::write(token_file_path(), token).context("failed to save token")
}

fn print_json<SerializableValue: serde::Serialize>(
    value: &SerializableValue,
) -> anyhow::Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}
