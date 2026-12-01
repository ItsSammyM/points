use std::{collections::VecDeque, net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket}, println, time::{Duration, SystemTime}};
use ecs::prelude::*;
use renet::{ClientId, ConnectionConfig, DefaultChannel, RenetServer, ServerEvent};
use renet_netcode::{NetcodeServerTransport, ServerAuthentication, ServerConfig};
use shared::*;

#[derive(Component)]
struct RenetServerStruct{
    server: RenetServer,
    transport: NetcodeServerTransport
}
impl RenetServerStruct{
    fn new()->Self{
        let server = RenetServer::new(ConnectionConfig::default());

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
        let transport = NetcodeServerTransport::new(server_config, socket).unwrap();

        Self { server, transport }
    }
}
fn main() {
    println!("Server Starting");
    
    SchedulerBuilder::new()
        .add_resource(RenetServerStruct::new())
        .add_simulation_tick_system(server_example_system)
        .add_start_system(debug_setup)
        .add_system(send_rigidbodies_over_network)
        .add_plugin(SimulationPlugin)
        .build_scheduler()
        .run_blocking(10.0);

    println!("Server close")
}
fn debug_setup(mut commands: ResMut<Commands>){
    commands
        .new_entity()
        .add_component(Gravity{accel: -1.0})
        .add_component(RigidbodyObject{
            pos: Vec2::new(10.0, 1000.0),
            vel: Vec2::new(0.0, 0.0),
            angle: 0.0,
            angle_vel: 1.0,
        })
        .add_component(GameObject);
}
fn send_rigidbodies_over_network(mut net: ResMut<RenetServerStruct>, query: Query<&RigidbodyObject>){
    for body in query {
        net.server.broadcast_message(
            DefaultChannel::ReliableOrdered,
            ServerClientMessage::ObjectData {
                netcode_id: NetcodeId(0),
                rigidbody: body.clone()
            }.serialize()
        );
    }
}
fn server_example_system(mut net: ResMut<RenetServerStruct>, dt: Res<DeltaTime>){
    let delta_time = dt.dt();

    let RenetServerStruct { ref mut server, ref mut transport } = *net;
    
    // Receive new messages and update clients
    transport.update(delta_time, server).unwrap();
    server.update(delta_time);
    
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
    // server.broadcast_message(DefaultChannel::ReliableOrdered, "server message");
    
    // // Send a text message for all clients
    // server.broadcast_message(DefaultChannel::ReliableOrdered, "server message");

    // let client_id: ClientId = 0;
    // // Send a text message for all clients except for Client 0
    // server.broadcast_message_except(client_id, DefaultChannel::ReliableOrdered, "server message");
    
    // // Send message to only one client
    // server.send_message(client_id, DefaultChannel::ReliableOrdered, "server message");

    // Send packets to clients using the transport layer
    transport.send_packets(server);
}