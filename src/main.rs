use clap::Parser;
use std::{net, io};

pub mod modes;
use modes::*;

// Network testing program. Simpler copy of NetCat.
fn main() -> io::Result<()> {
    let args = Arguments::parse();
    let socket = net::SocketAddr::new(args.address, args.port);
    match args.mode {
        ProgramMode::Server => server_mode(socket, args.protocol)?,
        ProgramMode::Client => client_mode(socket, args.protocol)?
    }
    Ok(())
}

#[derive(Debug, Parser)]
struct Arguments {
    mode: ProgramMode,
    address: net::IpAddr,
    port: u16,
    #[arg(default_value_t = CommunicationProtocol::Tcp)]
    protocol: CommunicationProtocol
}