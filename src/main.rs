// Every module has to be declared at the crate root, or Rust won't compile
// the file at all. These five lines are what turn our folders into modules.
mod dataaccess;
mod handlers;
mod models;
mod routes;
mod state;

use dataaccess::{dataaccess::Repo, postgres::PostgresRepo};

use state::AppContext;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let database_url = "postgresql://postgres:postgres@localhost:5432/taskr";
    let repo = PostgresRepo::new(database_url).await;
    repo.migrate().await;
    let  app_ctx = AppContext { repo };

    let app = routes::app(app_ctx);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to  start listener");
    println!("taskr running on http://localhost:3000");
    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
