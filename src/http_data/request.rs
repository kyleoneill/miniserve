use std::collections::HashMap;
use std::fmt::Display;
use std::io::Read;
use std::net::TcpStream;

use super::HttpMethod;

pub enum RequestParseError {
    // Reading data
    ReadDataToString,
    // Request line
    MissingRequestLine,
    MalformedRequestLine,
    InvalidMethod,
    // Header
    MalformedHeader,
}

impl Display for RequestParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let err_msg = match self {
            Self::ReadDataToString => "Failed to read request data to a string",
            Self::MissingRequestLine => "Request is missing the HTTP request line",
            Self::MalformedRequestLine => "Request contains an invalid HTTP request line",
            Self::InvalidMethod => "The supplied HTTP method is not valid",
            Self::MalformedHeader => "Invalid request header",
        };
        write!(f, "{}", err_msg)
    }
}

#[derive(Debug)]
pub struct RequestLine {
    pub method: HttpMethod,
    pub path: String,
    pub http_version: String,
}

impl RequestLine {
    pub fn from_request_segment(segment: &str) -> Result<Self, RequestParseError> {
        // Request line is the method, a space, the URI, a space, and then the HTTP version
        let split: Vec<&str> = segment.split_whitespace().collect();
        if split.len() != 3 {
            return Err(RequestParseError::MalformedRequestLine)
        }
        let method = match split[0].to_lowercase().as_str() {
            "get" => HttpMethod::GET,
            "put" => HttpMethod::PUT,
            "post" => HttpMethod::POST,
            "delete" => HttpMethod::DELETE,
            _ => return Err(RequestParseError::InvalidMethod)
        };

        // There should be a better way of doing this, replace() allocates a new string so this is allocating twice when we should be able to do it once
        let path = split[1].replace("..", "").replace("~", "");
        if path.chars().next().expect("There must be at least one char after splitting on a whitespace") != '/' {
            return Err(RequestParseError::MalformedRequestLine)
        }

        let http_version = split[2].to_owned(); // TODO: Actually validate this
        Ok(Self { method, path, http_version })
    }
}

#[derive(Debug)]
pub struct HttpRequest {
    pub request_line: RequestLine,
    pub headers: HashMap<String, String>,
    pub content: Option<String>,
}

impl HttpRequest {
    fn parse_header(data: &str) -> Result<(String, String), RequestParseError> {
        match data.split_once(":") {
            Some((key, value)) => {
                Ok((key.to_lowercase(), value.trim_start().to_owned()))
            },
            None => Err(RequestParseError::MalformedHeader)
        }
    }
    
    pub fn read_from_stream(stream: &mut TcpStream) -> Result<Self, RequestParseError> {
        // HTTP request consists of a request line, headers, and optional content. Each of these
        // is separated by `\r\n`. The request line is followed by headers. Headers are optionally
        // followed by a line which is solely `\r\n` and then content.

        // Read data from the stream into a buffer, convert that into a string
        // TODO: What happens when incoming data is more than a kb? This will often be the case
        //       for PUT/POST requests. Will likely have to loop this until len from stream.read()
        //       is smaller than 1024 (the read filled less than the entire buffer)
        let mut buffer: [u8; 1024] = [0; 1024];
        let len = match stream.read(&mut buffer) {
            Ok(len) => len,
            Err(_e) => return Err(RequestParseError::ReadDataToString)
        };
        let request_data = match str::from_utf8(&buffer[0..len]) {
            Ok(data) => data,
            Err(_e) => return Err(RequestParseError::ReadDataToString)
        };

        // Split the request data into lines
        // TODO: Test what happens if a request has content that contains `\r\n`
        let mut split_iter = request_data.split("\r\n");

        // Parse the request line
        let request_line = match split_iter.next() {
            Some(segment) => RequestLine::from_request_segment(segment),
            None => return Err(RequestParseError::MissingRequestLine)
        }?;

        // Parse headers
        let mut headers: HashMap<String, String> = HashMap::new();
        while let Some(data) = split_iter.next() {
            if data.is_empty() {
                break;
            }
            let (key, value) = Self::parse_header(data)?;
            headers.insert(key, value);
        }

        // Optional content
        let content = {
            let maybe_content = split_iter.collect::<Vec<&str>>().join("\r\n");
            if maybe_content.trim().is_empty() {
                None
            }
            else {
                Some(maybe_content)
            }
        };

        Ok(Self { request_line, headers, content })
    }
}
