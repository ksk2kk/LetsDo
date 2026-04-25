use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use serde_json::json;

pub struct ApiResponse<T: Serialize> {
    pub status: StatusCode,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            status: StatusCode::OK,
            data: Some(data),
            message: None,
        }
    }
    
    pub fn created(data: T) -> Self {
        Self {
            status: StatusCode::CREATED,
            data: Some(data),
            message: None,
        }
    }
    
    pub fn no_content() -> Self {
        Self {
            status: StatusCode::NO_CONTENT,
            data: None,
            message: None,
        }
    }
    
    pub fn with_message(status: StatusCode, message: String) -> Self {
        Self {
            status,
            data: None,
            message: Some(message),
        }
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        if self.status == StatusCode::NO_CONTENT {
            return self.status.into_response();
        }
        
        let body = if let Some(data) = self.data {
            json!({
                "success": true,
                "data": data
            })
        } else if let Some(message) = self.message {
            json!({
                "success": true,
                "message": message
            })
        } else {
            json!({
                "success": true
            })
        };
        
        (self.status, Json(body)).into_response()
    }
}
