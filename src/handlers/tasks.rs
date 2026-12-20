use axum::{
    extract::{Path, State}, // State is the extractor for shared data.
    http::StatusCode,
    Json,
};

use crate::state::AppContext;
use crate::{
    dataaccess::dataaccess::{Repo, RepoError},
    models::{CreateTask, Task, UpdateTask},
};

// CREATE.
// Two extractors: State gives us the shared data, Json gives us the body.
// State comes first, the body extractor comes last. That ordering rule again.
pub async fn create<R: Repo>(
    State(state): State<AppContext<R>>,
    Json(payload): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), RepoError>
where
    R: Clone + Send + Sync + 'static,
{
    state
        .repo
        .create_task(payload)
        .await
        .map(|task| (StatusCode::CREATED, Json(task)))
}

// READ ALL.
// Same signature as chapter six, but the tasks come from state now instead of
// being rebuilt on every request. That one change is the whole difference
// between a demo and an application.
pub async fn list<R: Repo>(State(state): State<AppContext<R>>) -> Result<Json<Vec<Task>>, RepoError>
where
    R: Clone + Send + Sync + 'static,
{
    state.repo.list_tasks().await.map(Json)
}

// READ ONE.
pub async fn get_one<R: Repo>(
    State(state): State<AppContext<R>>,
    Path(id): Path<String>,
) -> Result<Json<Task>, RepoError>
where
    R: Clone + Send + Sync + 'static,
{
    state
        .repo
        .get_task(id)
        .await
        .map(Json)
}

// UPDATE.
// PATCH means partial update, which is why UpdateTask used Option fields.
pub async fn update<R: Repo>(
    State(state): State<AppContext<R>>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, RepoError>
where
    R: Clone + Send + Sync + 'static,
{
    state
        .repo
        .update_task(id, payload)
        .await
        .map(Json)
      
}

// DELETE.
// Returning a bare StatusCode is fine. Axum makes a response with no body.
pub async fn delete<R: Repo>(State(state): State<AppContext<R>>, Path(id): Path<String>) -> Result<StatusCode, RepoError>
where
    R: Clone + Send + Sync + 'static,
{
    state.repo.delete_task(id).await.map(|_| StatusCode::NO_CONTENT)
}
