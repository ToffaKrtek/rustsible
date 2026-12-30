#![allow(unused)]
use std::{fmt::format, net::TcpListener};

use anyhow::{Result, anyhow};

use crate::server;

const DEFAULT_PORT: i32 = 9876;

pub struct Server {
    port: i32,
    listener: Option<TcpListener>,
}

impl Server {
    fn get_port(&self) -> i32 {
        self.port
    }
    fn bind_listener(&mut self) -> Result<()> {
        self.listener = Some(TcpListener::bind(format!("127.0.0.1:{}", self.port))?);
        Ok(())
    }

    fn run(&self) -> Result<()> {
        let listener = self
            .listener
            .as_ref()
            .ok_or_else(|| anyhow!("Сервер не привязан к порту"))?;

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    todo!("parse and send");
                }
                Err(e) => {
                    eprintln!("Ошибка приема соединения: {}", e);
                }
            }
        }
        Ok(())
    }
}

impl Default for Server {
    fn default() -> Self {
        Server {
            port: DEFAULT_PORT,
            listener: None,
        }
    }
}

fn create_server(port: Option<i32>) -> Result<Server> {
    let mut s = Server::default();
    if let Some(p) = port {
        s.port = p;
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_server() {
        let server = create_server(None).unwrap();
        assert_eq!(server.get_port(), DEFAULT_PORT)
    }

    #[test]
    fn test_create_server_with_port() {
        let server = create_server(Some(10000)).unwrap();
        assert_eq!(server.get_port(), 10000);
    }

    #[test]
    fn test_create_server_with_listener() {
        let mut server = create_server(None).unwrap();
        let res = server.bind_listener();
        assert!(res.is_ok());
    }

    #[test]
    fn test_fail_no_bind_run_server() {
        let server = create_server(None).unwrap();
        assert!(server.run().is_err());
    }
}
