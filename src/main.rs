use warp::{Filter, Rejection, Reply};
use serde::Serialize;
use std::sync::Arc;
use warp_custom_errors_demo::error::{AppError, handle_rejection};
use warp_custom_errors_demo::user::{UserStore, User};

#[tokio::main]
async fn main() {
    let store = Arc::new(UserStore::new());
    let divide = warp::path("divide")
        .and(warp::get())
        .and(warp::query::<std::collections::HashMap<String, String>>())
        .and_then(handle_divide);
    let users = {
        let store = store.clone();
        warp::path!("users" / u64)
            .and(warp::get())
            .and_then(move |id| handle_get_user(id, store.clone()))
    };
    let routes = divide.or(users)
        .recover(handle_rejection)
        .with(warp::reply::with::header("content-type", "application/json"));
    warp::serve(routes).run(([127, 0, 0, 1], 3030)).await;
}

async fn handle_divide(params: std::collections::HashMap<String, String>) -> Result<impl Reply, Rejection> {
    let a = params.get("a").and_then(|v| v.parse::<i64>().ok());
    let b = params.get("b").and_then(|v| v.parse::<i64>().ok());
    match (a, b) {
        (Some(a), Some(b)) => {
            if b == 0 {
                Err(warp::reject::custom(AppError::DivisionByZero))
            } else {
                #[derive(Serialize)]
                struct ResultObj { result: f64 }
                Ok(warp::reply::json(&ResultObj { result: a as f64 / b as f64 }))
            }
        }
        _ => Err(warp::reject::custom(AppError::InvalidQuery)),
    }
}

async fn handle_get_user(id: u64, store: Arc<UserStore>) -> Result<impl Reply, Rejection> {
    match store.get(id) {
        Some(user) => Ok(warp::reply::json(user)),
        None => Err(warp::reject::custom(AppError::UserNotFound)),
    }
}
