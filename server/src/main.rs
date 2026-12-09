use std::{collections::HashMap, println};
use ecs::prelude::*;
use renet::{ClientId, DefaultChannel};
use shared::*;

use crate::server_plugin::{RenetServerStruct, ServerPlugin};

mod server_plugin;

#[derive(Component)]
struct Players{
    players: HashMap<(ClientId, u8), PlayerID>
}

fn main() {
    println!("Server Starting");
    
    SchedulerBuilder::new()

        .add_plugin(ServerPlugin)
        .add_plugin(SimulationPlugin)

        .add_resource(Players{players: HashMap::new()})

        .add_start_system(debug_setup)
        .add_simulation_tick_system(send_objects_over_network)
        .add_simulation_tick_system(update_from_client_game_input)
        .add_simulation_tick_system(process_client_join_request)

        .build_scheduler()
        .run_blocking(60.0);
}
fn debug_setup(
    mut commands: ResMut<Commands>,
    mut id_generator: ResMut<IdGenerator>,
){
    commands
        .new_entity()
        .add_component(Gravity{accel: -0.1})
        .add_component(RigidbodyObject{
            pos: Vec2::new(50.0, 50.0),
            vel: Vec2::new(0.0, 5.0),
            angle: 0.0,
            angle_vel: 1.0,
        })
        .add_component(GameObject{netcode_id: NetcodeId(id_generator.next())});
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
    mut id_generator: ResMut<IdGenerator>,
    mut server: ResMut<RenetServerStruct>,
){
    for msg in message_reader.iter(&messages){
        let (ToServerMessage::JoinGameRequest{num_players}, client_id) = *msg else {break};
        let mut response = HashMap::new();

        for player in 0u8..*num_players {
            let new_player_id = PlayerID::new(id_generator.next());
            players.players.insert((*client_id, player), new_player_id);
            response.insert(player, new_player_id);
            
            commands
                .new_entity()
                .add_component(RigidbodyObject{
                    pos: Vec2::new(20.0, 20.0),
                    vel: Vec2::new(0.0, 0.0),
                    angle: 0.0,
                    angle_vel: 0.0,
                })
                .add_component(GameObject{netcode_id: NetcodeId(id_generator.next())})
                .add_component(PlayerObject{player: new_player_id});
            
            println!("Player joined. PlayerID: {:?}", new_player_id);
        }

        server.server.send_message(*client_id, DefaultChannel::ReliableOrdered, ToClientMessage::JoinGameResponse { player_ids: response }.serialize());
    }
}
