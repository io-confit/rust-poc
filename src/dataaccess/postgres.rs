use sqlx::postgres::PgPoolOptions;

use crate::{dataaccess::dataaccess::{Repo, RepoError}, models::{Task, UpdateTask}};

#[derive(Clone)]
pub struct PostgresRepo {
    pool: sqlx::PgPool,
}

fn parse_task_id(id: &str) -> Result<i32, RepoError> {
    id.parse().map_err(|_| RepoError::NotFound)
}

impl PostgresRepo {
    pub async fn new(db_url: &str) -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(db_url)
            .await.expect("Failed to connect to database");
       Self { pool }
    }
}

#[async_trait::async_trait]
impl Repo for PostgresRepo {
    async fn migrate(&self) -> () {
        sqlx::migrate!("./src/migrations/postgres")
            .run(&self.pool)
            .await.expect("Failed to run migrations");
    }
    
    async fn create_task(&self, task: crate::models::CreateTask) -> Result<crate::models::Task, RepoError> {
        sqlx::query_as::<_, Task>(
            "INSERT INTO tasks (title) VALUES ($1) RETURNING id::text  as id, title, completed"
        ).bind(task.title)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            tracing::error!(%error, "Failed to create task");
            RepoError::Internal("Failed to create task")
        })
    }

    async fn list_tasks(&self) -> Result<Vec<Task>, RepoError> {
        sqlx::query_as::<_, Task>(
            "SELECT id::text AS id, title, completed FROM tasks"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| {
            tracing::error!(%error, "Failed to list tasks");
            RepoError::Internal("Failed to list tasks")
        })
    }

    async fn get_task(&self, id: String) -> Result<Task, RepoError> {
        let task_id = parse_task_id(&id)?;
        sqlx::query_as::<_, Task>(
            "SELECT id::text AS id, title, completed FROM tasks WHERE id = $1"
        )
        .bind(task_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| {
            tracing::error!(%error, "Failed to get task");
            match  error {
                sqlx::Error::RowNotFound => RepoError::NotFound,
                _ => {
                    tracing::error!(%error, "Failed to get task");
                    RepoError::Internal("Failed to get task")
                }
            }
        })?
        .ok_or(RepoError::NotFound)
    }

    async fn update_task(&self, id: String, task: UpdateTask) -> Result<Task, RepoError> {
        let task_id = parse_task_id(&id)?;
        sqlx::query_as::<_, Task>(
            "UPDATE tasks SET title = coalesce($1, title), completed = coalesce($2, completed) WHERE id = $3 \
             RETURNING id::text AS id, title, completed"
        )
        .bind(task.title)
        .bind(task.done)
        .bind(task_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| {
            match  error {
                sqlx::Error::RowNotFound => RepoError::NotFound,
                _ => {
                    tracing::error!(%error, "Failed to update task");
                    RepoError::Internal("Failed to update task")
                }
            }
          
        })?
        .ok_or(RepoError::NotFound)
    }

    async fn delete_task(&self, id: String) -> Result<(), RepoError> {
        let task_id = parse_task_id(&id)?;
        let result = sqlx::query("DELETE FROM tasks WHERE id = $1")
            .bind(task_id)
            .execute(&self.pool)
            .await
            .map_err(|error| {
                tracing::error!(%error, "Failed to delete task");
                RepoError::Internal("Failed to delete task")
            })?;

        if result.rows_affected() == 0 {
            Err(RepoError::NotFound)
        } else {
            Ok(())
        }
    }
}
