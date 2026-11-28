use std::{net::{SocketAddr, UdpSocket}, println, time::{Duration, SystemTime}};

use renet::{ConnectionConfig, DefaultChannel, RenetClient};
use renet_netcode::{ClientAuthentication, NetcodeClientTransport};

fn main() {
    println!("Client Starting");

    let mut client = RenetClient::new(ConnectionConfig::default());

    // Setup transport layer using renet_netcode
    let server_addr: SocketAddr = "127.0.0.1:5000".parse().unwrap();

    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();
    let authentication = ClientAuthentication::Unsecure {
        server_addr,
        client_id: 0,
        user_data: None,
        protocol_id: 0,
    };

    let mut transport = NetcodeClientTransport::new(current_time, authentication, socket).unwrap();

    // Your gameplay loop
    loop {
        let delta_time = Duration::from_millis(16);
        // Receive new messages and update client
        client.update(delta_time);
        transport.update(delta_time, &mut client).unwrap();
        
        if client.is_connected() {
            // Receive message from server
            while let Some(message) = client.receive_message(DefaultChannel::ReliableOrdered) {
                // Handle received message
            }
            
            // Send message
            client.send_message(DefaultChannel::ReliableOrdered, "client text");
        }
    
        // Send packets to server using the transport layer
        let _ = transport.send_packets(&mut client);
        
        std::thread::sleep(delta_time); // Running at 60hz
    }
}
