mod http_data;

use std::{
    collections::HashMap, fs, io::Write, net::{TcpListener, TcpStream},
    fmt::Display,
};
use http_data::{
    response::{respond, ResponseContent},
    request::{HttpRequest},
    HttpStatusCode,
    default_headers,
};

const HTTP_VERSION: &'static str = "1.1";
const SERVER_NAME_AND_VERSION: &'static str = "CrabServe 0.1";

fn main() {
    let address = "127.0.0.1:8080";
    let listener = TcpListener::bind(address).expect("Failed to bind port");
    println!("Server started at address {}", address);
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => handle_connection(&mut stream),
            Err(e) => {
                println!("Failed to get an incoming stream with error: {:?}", e);
                break;
            }
        }
    };
    println!("Server closing");
}

fn handle_connection(stream: &mut TcpStream) {    
    let headers: HashMap<String, String> = default_headers(false);

    let request_data = match HttpRequest::read_from_stream(stream) {
        Ok(data) => data,
        Err(e) => {
            fail_handle_connection(stream, HttpStatusCode::InternalError, &headers, &e);
            return
        }
    };

    let desired_file_path = match request_data.request_line.path.as_str() {
        "/" => "./serve/index.html".to_owned(),
        _ => format!("./serve{}", request_data.request_line.path.as_str()),
    };
    let content = match fs::read_to_string(desired_file_path) {
        Ok(file_content) => file_content,
        Err(_e) => {
            fail_handle_connection(stream, HttpStatusCode::NotFound, &headers, &"Data at the specified path not found.");
            return
        }
    };

    let response_content = ResponseContent::text_content(content);
    let response = match respond(HttpStatusCode::Ok, &headers, Some(response_content)) {
        Ok(response) => response,
        Err(e) => {
            fail_handle_connection(stream, HttpStatusCode::InternalError, &headers, &e);
            return
        },
    };
    let _ = stream.write_all(response.as_bytes());
}

fn fail_handle_connection<T: Display>(stream: &mut TcpStream, status_code: HttpStatusCode, headers: &HashMap<String, String>, failure_message: &T) {
    let error_content = ResponseContent::text_content(failure_message.to_string());
    match respond(status_code, &headers, Some(error_content)) {
        Ok(error_response) => {
            let _ = stream.write_all(error_response.as_bytes());
        },
        Err(_) => {
            // Log that we failed to fail, something has gone very wrong?
            let _ = stream.shutdown(std::net::Shutdown::Both);
            return
        }
    }
}
