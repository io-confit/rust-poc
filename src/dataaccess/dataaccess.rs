use axum::response::IntoResponse;

use axum::http::StatusCode;

use crate::models::{CreateTask, Task, UpdateTask};

#[async_trait::async_trait]
pub trait Repo : Clone + Send + Sync + 'static {
    async fn migrate(&self) ->();
    async fn create_task(&self, task: CreateTask) -> Result<Task, RepoError>;
    async fn list_tasks(&self) -> Result<Vec<Task>, RepoError>;
    async fn get_task(&self, id: String) -> Result<Task, RepoError>;
    async fn update_task(&self, id: String, task: UpdateTask) -> Result<Task, RepoError>;
     async fn delete_task(&self, id: String) -> Result<(), RepoError>;
}

pub enum RepoError {
    NotFound,
    Internal(&'static str),
}

impl IntoResponse for RepoError {
    fn into_response(self) -> axum::response::Response {
        match self {
            RepoError::NotFound => StatusCode::NOT_FOUND.into_response(),
            RepoError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg).into_response(),
        }
    }
}