use std::{net, io, time::Duration};
use colored::Color;
use clap::ValueEnum;

pub fn server_mode(sock_addr: net::SocketAddr, proto: CommunicationProtocol) -> io::Result<()> {
    match proto {
        CommunicationProtocol::Tcp => {
            let mut server_socket = net::TcpListener::bind(sock_addr)?;
        }
        CommunicationProtocol::Udp => {
            let mut server_socket = net::UdpSocket::bind(sock_addr)?;
        }
    }
    Ok(())
}

pub fn client_mode(sock_addr: net::SocketAddr, proto: CommunicationProtocol) -> io::Result<()> {
    match proto {
        CommunicationProtocol::Tcp => {
            let mut conn = net::TcpStream::connect_timeout(&sock_addr, Duration::from_secs(3))?;
        }
        CommunicationProtocol::Udp => {
            let mut conn = net::UdpSocket::bind("0.0.0.0:8080")?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CommunicationProtocol {
    Tcp,
    Udp
}

impl ToString for CommunicationProtocol {
    fn to_string(&self) -> String {
        match self {
            CommunicationProtocol::Tcp => String::from("tcp"),
            CommunicationProtocol::Udp => String::from("udp")
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ProgramMode {
    Server,
    Client
}