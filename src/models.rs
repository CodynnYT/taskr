use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// `pub` means public: visible outside this file. Without it, everything in a
// Rust module is private, including struct fields. Since these types get used
// by the handlers in another file, they and their fields need to be pub.
#[derive(Serialize, FromRow)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

#[derive(Deserialize)]
pub struct CreateTask {
    pub title: String,
}

// NEW: what a client may send when updating. Both fields are Option, which
// means "you may include this or leave it out." Send just {"done": true} and
// the title is left alone. That's a partial update, and Option models it
// exactly, with no special cases and no magic values.
#[derive(Deserialize)]
pub struct UpdateTask {
    pub title: Option<String>,
    pub done: Option<bool>,
}
