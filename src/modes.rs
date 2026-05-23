use std::{net, time::Duration};
use std::thread;
use std::sync::{Arc, Mutex};
use std::io::{self, Read};
use clap::ValueEnum;

pub fn server_mode(sock_addr: net::SocketAddr, proto: CommunicationProtocol) -> io::Result<()> {
    let running = Arc::new(Mutex::new(true));
    let running_clone = Arc::clone(&running);
    let shutdown_thread = thread::spawn(move || user_shutdown(running_clone));

    match proto {
        CommunicationProtocol::Tcp => {
            let server_socket = net::TcpListener::bind(sock_addr)?;
            server_socket.set_nonblocking(true)?;
            while *running.lock().unwrap() {
                if let Ok((mut client_conn, client_addr)) = server_socket.accept() {
                    client_conn.set_read_timeout(Some(Duration::from_millis(500)))?;
                    println!("Connection from {} accepted", client_addr);
                    let mut buffer = [0; 256];
                    while *running.lock().unwrap() {
                        if let Ok(msg_size) = client_conn.read(&mut buffer) {
                            if msg_size != 0 {
                                let msg = String::from_utf8_lossy(&buffer[0..msg_size]).to_string();
                                print!("{}", msg);
                                buffer.fill(0);
                            }
                            else {
                                println!("Connection closed");
                                break;
                            }
                        }
                    }
                }
                else {
                    thread::sleep(Duration::from_millis(250));
                }
            }
        }

        CommunicationProtocol::Udp => {
            let server_socket = net::UdpSocket::bind(sock_addr)?;
            server_socket.set_read_timeout(Some(Duration::from_millis(500)))?;
            let mut buffer = [0;1024];
            while *running.lock().unwrap() {
                if let Ok((msg_size, client_addr)) = server_socket.recv_from(&mut buffer) {
                    println!("Message from {}", client_addr);
                    let msg = String::from_utf8_lossy(&buffer[0..msg_size]).to_string();
                    print!("{}", msg);
                    buffer.fill(0);
                }
            }
        }
    }

    shutdown_thread.join().unwrap();
    println!("Server closed");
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

fn user_shutdown(running_condition: Arc<Mutex<bool>>) {
    let mut user_buffer = String::new();
    println!("Press enter to close server");
    io::stdin().read_line(&mut user_buffer).unwrap();
    let mut running_lock = running_condition.lock().unwrap();
    *running_lock = false;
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