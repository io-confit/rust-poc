use axum::{routing::get, Router};

use crate::dataaccess::dataaccess::Repo;
use crate::handlers::tasks;
use crate::state::AppContext;

// The whole URL map, extracted into one function. main.rs no longer knows or
// cares what the routes are, and this file doesn't know how the server starts.
// That separation is why you can read either one on its own.
pub fn app<R: Repo>(state: AppContext<R>) -> Router {
    Router::new()
        .route("/health", get(health))
        // Collection routes: list them all, or create a new one.
        .route("/tasks", get(tasks::list).post(tasks::create))
        // Item routes: all three act on ONE task, identified by the URL.
        // patch = partial update. delete = remove.
        .route(
            "/tasks/{id}",
            get(tasks::get_one)
                .patch(tasks::update)
                .delete(tasks::delete),
        )
        // .with_state() hands the state to the router. Until you call this,
        // the router isn't finished. The compiler literally won't let you
        // serve it, because it knows a state is still missing.
        .with_state(state)
}

async fn health() -> &'static str {
    "ok"
}

#[cfg(test)]
mod tests {

    use axum::http::StatusCode;

    const APP_BASE_URL: &str = "http://localhost:3000";

    #[tokio::test]
    async fn create_task_over_http_returns_created_task() {
        let response = reqwest::Client::new()
            .post(format!("{APP_BASE_URL}/tasks"))
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(r#"{"title":"Test task"}"#)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
        let body = response.text().await.unwrap();
        print!("body: {body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert!(json["id"].is_string());
        assert_eq!(json["title"], "Test task");
        assert_eq!(json["done"], false);
    }

    #[tokio::test]
    async fn update_created_task() {
        let response = reqwest::Client::new()
            .post(format!("{APP_BASE_URL}/tasks"))
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(r#"{"title":"Test task 2"}"#)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
        let body = response.text().await.unwrap();
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let id =  json["id"].as_str().unwrap();
        assert_eq!(json["title"], "Test task 2");
        assert_eq!(json["done"], false);

        let response = reqwest::Client::new()
            .patch(format!("{APP_BASE_URL}/tasks/{id}"))
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(r#"{"done": true}"#)
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.text().await.unwrap();
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert!(json["id"].as_str().unwrap().eq(id));
        assert_eq!(json["title"], "Test task 2");
        assert_eq!(json["done"], true);
    }

    #[tokio::test]
    async fn get_missing_task_over_http_returns_not_found() {
        let response = reqwest::Client::new()
            .get(format!("{APP_BASE_URL}/tasks/999"))
            .send()
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
