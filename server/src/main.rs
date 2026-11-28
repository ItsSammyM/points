use std::{net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket}, time::{Duration, SystemTime}};
use shared::Vec2;
use ecs::prelude::*;
use renet::{ClientId, ConnectionConfig, DefaultChannel, RenetServer, ServerEvent};
use renet_netcode::{NetcodeServerTransport, ServerAuthentication, ServerConfig};

#[derive(Component)]
struct PlayerID;

struct WorldSize(Vec2);

#[derive(Component)]
struct GameObject;
#[derive(Component)]
struct BulletObject;
#[derive(Component)]
struct PlayerObject;


#[derive(Component)]
struct Health{
    current: f32,
    max: f32
}

#[derive(Component)]
struct RigidbodyObject{
    pos: Vec2,
    vel: Vec2,
    angle: f32,
    angle_vel: f32,
}
#[derive(Component)]
enum Collider{
    Rectangle{
        width: f32,
        height: f32
    },
    Circle{
        radius: f32,
    }
}

fn main() {
    println!("Server Starting");

    let mut server = RenetServer::new(ConnectionConfig::default());

    // Setup transport layer using renet_netcode
    const SERVER_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 5000);
    let socket: UdpSocket = UdpSocket::bind(SERVER_ADDR).unwrap();
    let server_config = ServerConfig {
        current_time: SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap(),
        max_clients: 64,
        protocol_id: 0,
        public_addresses: vec![SERVER_ADDR],
        authentication: ServerAuthentication::Unsecure
    };
    let mut transport = NetcodeServerTransport::new(server_config, socket).unwrap();

    // Your gameplay loop
    loop {
        let delta_time = Duration::from_millis(16);
        // Receive new messages and update clients
        server.update(delta_time);
        let _ = transport.update(delta_time, &mut server);
        
        // Check for client connections/disconnections
        while let Some(event) = server.get_event() {
            match event {
                ServerEvent::ClientConnected { client_id } => {
                    println!("Client {client_id} connected");
                }
                ServerEvent::ClientDisconnected { client_id, reason } => {
                    println!("Client {client_id} disconnected: {reason}");
                }
            }
        }

        // Receive message from channel
        for client_id in server.clients_id() {
            // The enum DefaultChannel describe the channels used by the default configuration
            while let Some(message) = server.receive_message(client_id, DefaultChannel::ReliableOrdered) {
                // Handle received message
            }
        }
        
        // Send a text message for all clients
        server.broadcast_message(DefaultChannel::ReliableOrdered, "server message");

        let client_id: ClientId = 0;
        // Send a text message for all clients except for Client 0
        server.broadcast_message_except(client_id, DefaultChannel::ReliableOrdered, "server message");
        
        // Send message to only one client
        server.send_message(client_id, DefaultChannel::ReliableOrdered, "server message");
    
        // Send packets to clients using the transport layer
        transport.send_packets(&mut server);

        std::thread::sleep(delta_time); // Running at 60hz
    }
}
