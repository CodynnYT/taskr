use axum::{extract::Request, http::HeaderValue, middleware::Next, response::Response};
use uuid::Uuid;

pub async fn request_id(req: Request, next: Next) -> Response {
    
    let id = Uuid::new_v4().to_string();
    
    let mut response = next.run(req).await;
    
    response
        .headers_mut()
        .insert("x-request-id", HeaderValue::from_str(&id).unwrap());
    
    response
}
