use std::{net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket}, time::SystemTime};

use ecs::prelude::*;
use renet::{ClientId, ConnectionConfig, DefaultChannel, RenetServer, ServerEvent};
use renet_netcode::{NetcodeServerTransport, ServerAuthentication, ServerConfig};
use shared::{SimulationStepTimerBuilder, ToServerMessage};

pub struct ServerPlugin;
impl Plugin for ServerPlugin{
    fn add_plugin(self, builder: ecs::prelude::SchedulerBuilder)->ecs::prelude::SchedulerBuilder {
        builder
            .add_resource(RenetServerStruct::new())
            .add_messages::<(ToServerMessage, ClientId)>()
            .add_simulation_tick_system(server_netcode)
    }
}

#[derive(Component)]
pub struct RenetServerStruct{
    pub server: RenetServer,
    pub transport: NetcodeServerTransport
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

fn server_netcode(
    mut net: ResMut<RenetServerStruct>,
    dt: Res<DeltaTime>,
    mut messages: ResMut<Messages<(ToServerMessage, ClientId)>>,

){
    let delta_time = dt.dt();

    let RenetServerStruct { ref mut server, ref mut transport } = *net;
    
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

    for client_id in server.clients_id() {

        for channel in [DefaultChannel::ReliableOrdered, DefaultChannel::ReliableUnordered, DefaultChannel::Unreliable] {
            let channel: u8 = channel.into();
            while let Some(message) = server.receive_message(client_id, channel) {

                if let Result::Ok(message) = ToServerMessage::deserialize(message.to_vec()){
                    println!("Client says: {:?}", message);
                    messages.write((message, client_id));
                }else{
                    println!("Client says: {:?}", message);
                }
            }
        }
    }

    transport.send_packets(server);
}