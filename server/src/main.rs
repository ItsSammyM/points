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
        .add_messages::<ServerClientMessage>()
        .add_simulation_tick_system(server_example_system)
        .add_start_system(debug_setup)
        .add_simulation_tick_system(send_objects_over_network)
        .add_simulation_tick_system(process_client_input)
        .add_plugin(SimulationPlugin)
        .build_scheduler()
        .run_blocking(60.0);

    println!("Server close")
}
fn debug_setup(mut commands: ResMut<Commands>){
    commands
        .new_entity()
        .add_component(Gravity{accel: -0.1})
        .add_component(RigidbodyObject{
            pos: Vec2::new(50.0, 50.0),
            vel: Vec2::new(0.0, 5.0),
            angle: 0.0,
            angle_vel: 1.0,
        })
        .add_component(GameObject{netcode_id: NetcodeId(0)});


    commands
        .new_entity()
        .add_component(RigidbodyObject{
            pos: Vec2::new(20.0, 20.0),
            vel: Vec2::new(0.0, 0.0),
            angle: 0.0,
            angle_vel: 1.0,
        })
        .add_component(GameObject{netcode_id: NetcodeId(1)})
        .add_component(PlayerObject{player: PlayerID::new(0)});
}
fn send_objects_over_network(
    mut net: ResMut<RenetServerStruct>,
    query: Query<(&GameObject, &RigidbodyObject, Option<&PlayerObject>)>
){
    for (netcode_id, body, player) in query {
        net.server.broadcast_message(
            DefaultChannel::Unreliable,
            ServerClientMessage::ObjectData {
                netcode_id: netcode_id.netcode_id,
                rigidbody: body.clone(),
                player: player.map(|p|p.player)
            }.serialize()
        );
    }
}
fn process_client_input(
    messages: Res<Messages<ServerClientMessage>>,
    mut message_reader: Local<MessageReader>,
    mut players: Query<(&PlayerObject, &mut RigidbodyObject)>
){
    for msg in message_reader.iter(&messages){
        match *msg {
            ServerClientMessage::PlayerGameInput(player_game_input) => {
                
                for (_, body) in players.iter_mut() {
                    (*body).vel = player_game_input.wish_move * 10.0;    
                }

            },
            _ => {}
        }
    }
}
fn server_example_system(mut net: ResMut<RenetServerStruct>, dt: Res<DeltaTime>, mut messages: ResMut<Messages<ServerClientMessage>>){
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
        while let Some(message) = server.receive_message(client_id, DefaultChannel::Unreliable) {
            // Handle received message
             if let Result::Ok(message) = ServerClientMessage::deserialize(message.to_vec()){
                // println!("Server says: {:?}", message);
                messages.write(message);
            }else{
                println!("Client says: {:?}", message);
            }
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