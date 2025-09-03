use std::collections::HashMap;
use std::fmt::Write;

use crate::HTTP_VERSION;

use super::HttpStatusCode;
use super::HttpContentType;

pub struct ResponseContent {
    content_type: HttpContentType,
    content: String,
}

impl ResponseContent {
    pub fn text_content(content: String) -> Self {
        Self { content_type: HttpContentType::Text, content }
    }
    pub fn json_content(content: String) -> Self {
        Self { content_type: HttpContentType::Json, content }
    }
}

pub fn respond(
    status_code: HttpStatusCode,
    headers: &HashMap<String, String>,
    content: Option<ResponseContent>,
) -> Result<String, &'static str> {
    // TODO: Actual error handling
    let mut response = format!("HTTP/{} {}\r\n", HTTP_VERSION, status_code.to_string());
    for (key, value) in headers.iter() {
        if let Err(_e) = write!(&mut response, "{}: {}\r\n", key, value) {
            return Err("Failed to construct a response")
        }
    }
    if let Some(content) = content {
        let content_len = content.content.len();
        if let Err(_e) = write!(&mut response, "Content-Type: {}\r\nContent-Length: {}\r\n\r\n{}", content.content_type.to_string(), content_len.to_string(), content.content) {
            return Err("Failed to construct a response")
        }
    }
    Ok(response)
}
