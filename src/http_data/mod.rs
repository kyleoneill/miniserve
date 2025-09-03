pub mod response;
pub mod request;

use std::fmt::Display;
use std::collections::HashMap;

use crate::SERVER_NAME_AND_VERSION;

#[derive(Debug)]
pub enum HttpMethod {
    GET,
    PUT,
    POST,
    DELETE,
}

pub enum HttpStatusCode {
    Ok,
    NotFound,
    InternalError,
}

impl Display for HttpStatusCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Ok => "200 OK",
            Self::NotFound => "404 Not Found",
            Self::InternalError => "500 Internal Server Error",
        };
        write!(f, "{}", s)
    }
}

pub enum HttpContentType {
    Text,
    Json,
}

impl Display for HttpContentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Text => "text/html",
            Self::Json => "application/json",
        };
        write!(f, "{}", s)
    }
}

pub fn default_headers(keep_alive: bool) -> HashMap<String, String> {
    let connection = match keep_alive {
        true => "keep-alive".to_string(),
        false => "close".to_owned(),
    };
    let mut res = HashMap::new();
    res.insert("Server".to_owned(), SERVER_NAME_AND_VERSION.to_owned());
    res.insert("Connection".to_owned(), connection);
    res
}
