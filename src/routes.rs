use axum::{routing::get, Router};

use crate::handlers::tasks;
use crate::state::AppState;
use axum::middleware;
use tower_http::trace::TraceLayer;
use crate::middlewares::request_id;
use crate::visitor::identify_visitor;

// The whole URL map, extracted into one function. main.rs no longer knows or
// cares what the routes are, and this file doesn't know how the server starts.
// That separation is why you can read either one on its own.
pub fn app(state: AppState) -> Router {
    let visitor_layer = middleware::from_fn_with_state(state.clone(), identify_visitor);

    Router::new()
        .route("/health", get(health))
        // Collection routes: list them all, or create a new one.
        .route("/tasks", get(tasks::list).post(tasks::create))
        // Item routes: all three act on ONE task, identified by the URL.
        // patch = partial update. delete = remove.
        .route(
            "/tasks/{id}",
            get(tasks::get_one).patch(tasks::update).delete(tasks::delete),
        )
        // .with_state() hands the state to the router. Until you call this,
        // the router isn't finished. The compiler literally won't let you
        // serve it, because it knows a state is still missing.
        .with_state(state)
        .layer(visitor_layer)
        .layer(middleware::from_fn(request_id))
        .layer(TraceLayer::new_for_http())
}

async fn health() -> &'static str {
    "ok"
}


// user browsed /post
// first middleware: attaching header that has a UUID
// handler: business logic / sends data