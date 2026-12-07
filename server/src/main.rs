use std::{collections::HashMap, net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket}, println, time::SystemTime};
use ecs::prelude::*;
use renet::{ClientId, ConnectionConfig, DefaultChannel, RenetServer, ServerEvent};
use renet_netcode::{NetcodeServerTransport, ServerAuthentication, ServerConfig};
use shared::*;

#[derive(Component)]
struct Players{
    players: HashMap<(ClientId, u8), PlayerID>
}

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
        .add_messages::<(ToServerMessage, ClientId)>()
        .add_resource(Players{players: HashMap::new()})
        .add_simulation_tick_system(server_example_system)
        .add_start_system(debug_setup)
        .add_simulation_tick_system(send_objects_over_network)
        .add_simulation_tick_system(update_from_client_game_input)
        .add_simulation_tick_system(process_client_join_request)
        .add_plugin(SimulationPlugin)
        .build_scheduler()
        .run_blocking(60.0);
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
}
fn send_objects_over_network(
    mut net: ResMut<RenetServerStruct>,
    query: Query<(&GameObject, &RigidbodyObject, Option<&PlayerObject>)>
){
    for (netcode_id, body, player) in query {
        net.server.broadcast_message(
            DefaultChannel::Unreliable,
            ToClientMessage::ObjectData {
                netcode_id: netcode_id.netcode_id,
                rigidbody: body.clone(),
                player: player.map(|p|p.player)
            }.serialize()
        );
    }
}
fn update_from_client_game_input(
    messages: Res<Messages<(ToServerMessage, ClientId)>>,
    mut message_reader: Local<MessageReader>,
    mut players: Query<(&PlayerObject, &mut RigidbodyObject)>
){
    for msg in message_reader.iter(&messages){
        if let (ToServerMessage::PlayerGameInput(player_game_input), _) = *msg {   

            for (player, body) in players.iter_mut() {
                
                if let Some(player_game_input) = player_game_input.get(&player.player) {
                    (*body).vel = player_game_input.wish_move * 10.0;    
                }
            }
        }
    }
}
fn process_client_join_request(
    messages: Res<Messages<(ToServerMessage, ClientId)>>,
    mut message_reader: Local<MessageReader>,
    mut commands: ResMut<Commands>,
    mut players: ResMut<Players>,
    mut server: ResMut<RenetServerStruct>,
){
    for msg in message_reader.iter(&messages){
        let (ToServerMessage::JoinGameRequest{num_players}, client_id) = *msg else {break};
        let mut response = HashMap::new();

        for player in 0u8..*num_players {
            let unused_player_id = PlayerID::new(1 + players.players.iter().fold(0, |_, (_,id)|id.id()));
            players.players.insert((*client_id, player), unused_player_id);
            response.insert(player, unused_player_id);
            commands
                .new_entity()
                .add_component(RigidbodyObject{
                    pos: Vec2::new(20.0, 20.0),
                    vel: Vec2::new(0.0, 0.0),
                    angle: 0.0,
                    angle_vel: 0.0,
                })
                .add_component(GameObject{netcode_id: NetcodeId(1)})
                .add_component(PlayerObject{player: unused_player_id});
            println!("Player joined. PlayerID: {:?}", unused_player_id);
        }

        server.server.send_message(*client_id, DefaultChannel::ReliableOrdered, ToClientMessage::JoinGameResponse { player_ids: response }.serialize());
    }
}
fn server_example_system(
    mut net: ResMut<RenetServerStruct>,
    dt: Res<DeltaTime>,
    mut messages: ResMut<Messages<(ToServerMessage, ClientId)>>,

){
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
             if let Result::Ok(message) = ToServerMessage::deserialize(message.to_vec()){
                println!("Client says: {:?}", message);
                messages.write((message, client_id));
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