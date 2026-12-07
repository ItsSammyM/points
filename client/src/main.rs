use std::{collections::{HashMap, HashSet}, net::{SocketAddr, UdpSocket}, println, time::SystemTime};
use ecs::prelude::*;
use rand::Rng;
use sdl3::{
    EventPump, GamepadSubsystem, event::Event, gamepad::{Axis, Button, Gamepad},
    keyboard::{Keycode, Scancode}, pixels::Color, render::{Canvas, FRect}, video::Window
};
use shared::*;
use renet::{ConnectionConfig, DefaultChannel, RenetClient};
use renet_netcode::{ClientAuthentication, NetcodeClientTransport};

#[derive(Component)]
struct RenetClientStruct{
    client: RenetClient,
    transport: NetcodeClientTransport,
}
impl RenetClientStruct{
    fn new()->Self{
        let client = RenetClient::new(ConnectionConfig::default());
        let mut rng = rand::rng();

        // Setup transport layer using renet_netcode
        let server_addr: SocketAddr = "127.0.0.1:5000".parse().unwrap();

        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();
        let authentication = ClientAuthentication::Unsecure {
            server_addr,
            client_id: rng.next_u64(),
            user_data: None,
            protocol_id: 0,
        };

        let transport = NetcodeClientTransport::new(current_time, authentication, socket).unwrap();
    
        Self { client, transport }
    }
}

#[derive(Component)]
struct MyPlayers{
    players: HashMap<u8, PlayerID>
}

#[derive(Component)]
struct SDLCanvas{
    canvas: Canvas<Window>
}
#[derive(Component)]
struct SDLEventPump{
    event_pump: EventPump
}
#[derive(Component)]
struct SDLGamepadSubsystem{
    gamepad_subsystem: GamepadSubsystem
}

#[derive(Component)]
struct GamepadToPlayerMap{
    active_gamepad: Option<Gamepad>
}


fn main() {
    println!("Client Starting");

    let sdl = sdl3::init().expect("sdl failed to init");
    let video = sdl.video().expect("sdl failed to get video");
    let window = video
        .window("Rust SDL3 2D + Controller", 800, 600)
        .position_centered()
        .build()
        .expect("sdl failed to get window");

    let canvas = window.into_canvas();
    let event_pump = sdl.event_pump().expect("sdl failed to create event pump");

    let gamepad_subsystem = sdl.gamepad().expect("sdl failed to create gamepad subsystem");

    SchedulerBuilder::new()
        .add_resource(RenetClientStruct::new())
        .add_messages::<ToClientMessage>()
        .add_resource(SDLCanvas{canvas})
        .add_resource(SDLEventPump{event_pump})
        .add_resource(SDLGamepadSubsystem{gamepad_subsystem})
        .add_resource(MyPlayers{players: HashMap::new()})
        .add_resource(GamepadToPlayerMap{active_gamepad: None})
        .add_plugin(SimulationPlugin)
        .add_plugin(RunBlockingPlugin)
        .add_simulation_tick_system(client_netcode)
        .add_simulation_tick_system(process_server_join_response)
        .add_simulation_tick_system(update_and_spawn_server_objects)
        .add_system(draw_canvas)
        .add_system(event_pump_stuff)
        .build_scheduler()
        .run_blocking(60.0);
}
fn client_netcode(mut net: ResMut<RenetClientStruct>, mut msgs: ResMut<Messages<ToClientMessage>>, dt: Res<DeltaTime>){
    let delta_time = dt.dt();
    let RenetClientStruct { ref mut client, ref mut transport } = *net;
    // Receive new messages and update client
    transport.update(delta_time, client).unwrap();
    client.update(delta_time);
    
    if client.is_connected() {
        // Receive message from server
        while let Some(message) = client.receive_message(DefaultChannel::Unreliable) {
            // Handle received message
            if let Result::Ok(message) = ToClientMessage::deserialize(message.to_vec()){
                println!("Server says: {:?}", message);
                msgs.write(message);
            }else{
                println!("Server says: {:?}", message);
            }
        }
        
        // Send message
        // client.send_message(DefaultChannel::ReliableOrdered, "client text");
    }

    // Send packets to server using the transport layer
    let _ = transport.send_packets(client);
}


fn process_server_join_response(
    messages: Res<Messages<ToClientMessage>>,
    mut msg_reader: Local<MessageReader>,

    mut my_players: ResMut<MyPlayers>
){
    for msg in msg_reader.iter(&messages){
        let ToClientMessage::JoinGameResponse { player_ids } = *msg else {break};
        for (my_id, player_id) in player_ids {
            my_players.players.insert(*my_id, *player_id);
        }
    }
}

fn update_and_spawn_server_objects(
    messages: Res<Messages<ToClientMessage>>,
    mut msg_reader: Local<MessageReader>,
    mut commands: ResMut<Commands>,
    mut bodies: Query<(&GameObject, &mut RigidbodyObject)>,

    mut already_spawned: Local<HashSet<NetcodeId>>
){
    already_spawned.clear();
    for msg in msg_reader.iter(&messages) {
        if let ToClientMessage::ObjectData { netcode_id, rigidbody, player } = *msg {
            if let Some((_, body)) = bodies.iter_mut().find(|(id, _)|{id.netcode_id == *netcode_id}) {
                **body = rigidbody.clone();
            }else if !already_spawned.contains(netcode_id) {

                let object = 
                commands
                    .new_entity()
                    .add_component(rigidbody.clone())
                    .add_component(GameObject{netcode_id: *netcode_id});
                player.map(|player|object.add_component(PlayerObject{player}));

                println!("OBJECT SPAWNED");
                already_spawned.insert(*netcode_id);
            }
        }
    }
}

fn draw_canvas(
    mut canvas: ResMut<SDLCanvas>,
    bodies: Query<&RigidbodyObject>
){
    let canvas = &mut canvas.canvas;
    // 1. Clear background
    canvas.set_draw_color(Color::RGB(25, 25, 35));
    canvas.clear();

    // 2. Draw filled rectangle
    canvas.set_draw_color(Color::RGB(80, 200, 120));
    canvas.fill_rect(FRect::new(5.0, 5.0, 20.0, 20.0)).expect("driver failure");

    // // 3. Draw rectangle outline
    // canvas.set_draw_color(Color::RGB(255, 255, 255));
    // canvas.draw_rect(FRect::new(50.0, 50.0, 700.0, 500.0)).expect("driver failure");

    // // 4. Draw a line
    // canvas.set_draw_color(Color::RGB(255, 100, 100));
    // canvas.draw_line(FPoint::new(0.0, 0.0), FPoint::new(800.0, 600.0)).expect("driver failure");


    for body in bodies {
        let rect = FRect::new(body.pos.x, body.pos.y, 20.0, 20.0);
        canvas.set_draw_color(Color::RGB(80, 200, 120));
        canvas.fill_rect(rect).expect("driver failure");
    }


    canvas.present();
}

fn event_pump_stuff(
    mut event_pump: ResMut<SDLEventPump>,
    mut exit: ResMut<RunBlockingExit>,
    mut active_gamepad: ResMut<GamepadToPlayerMap>,
    gamepad_subsystem: ResMut<SDLGamepadSubsystem>,

    mut client: ResMut<RenetClientStruct>,
    my_players: Res<MyPlayers>,
){
    for event in event_pump.event_pump.poll_iter() {
        match event {
            Event::Quit { .. } |
            Event::KeyDown {keycode: Some(Keycode::Escape), ..} => exit.exit(),
            Event::KeyDown {keycode: Some(Keycode::R), ..} => client.client.send_message(DefaultChannel::ReliableOrdered, ToServerMessage::JoinGameRequest { num_players: 1 }.serialize()),
            
            // Fires on startup for connected controllers AND when hotplugged
            Event::ControllerDeviceAdded { which, .. } => {
                if active_gamepad.active_gamepad.is_none() {
                    if let Ok(gp) = gamepad_subsystem.gamepad_subsystem.open(sdl3::sys::joystick::SDL_JoystickID(which)) {
                        println!("Connected: {}", gp.name().unwrap_or_default());
                        active_gamepad.active_gamepad = Some(gp);
                    }
                }
            }

            // Clean up if the active controller is unplugged
            Event::ControllerDeviceRemoved { which, .. } => {
                if let Some(ref gp) = active_gamepad.active_gamepad {
                    if gp.id().ok() == Some(sdl3::sys::joystick::SDL_JoystickID(which)) {
                        println!("Controller disconnected");
                        active_gamepad.active_gamepad = None;
                    }
                }
            }
            _ => {}
            
        }
    }

    let mut game_input = PlayerGameInput{
        wish_move: Vec2::new(0.0, 0.0)
    };

    let keys = event_pump.event_pump.keyboard_state();
    if keys.is_scancode_pressed(Scancode::W) {
        game_input.wish_move.y -= 1.0;
    }
    if keys.is_scancode_pressed(Scancode::S) {
        game_input.wish_move.y += 1.0;
    }
    if keys.is_scancode_pressed(Scancode::A) {
        game_input.wish_move.x -= 1.0;
    }
    if keys.is_scancode_pressed(Scancode::D) {
        game_input.wish_move.x += 1.0;
    }

    const DEADZONE: f32 = 8000f32;
    if let Some(ref gp) = active_gamepad.active_gamepad {
        let raw_x = gp.axis(Axis::LeftX) as f32;
        let raw_y = gp.axis(Axis::LeftY) as f32;

        if raw_x.abs() > DEADZONE {
            game_input.wish_move.x += raw_x / 32767.0;
        }
        if raw_y.abs() > DEADZONE {
            game_input.wish_move.y += raw_y / 32767.0;
        }

        if gp.button(Button::DPadUp) {
            game_input.wish_move.y -= 1.0;
        }
        if gp.button(Button::DPadDown) {
            game_input.wish_move.y += 1.0;
        }
        if gp.button(Button::DPadLeft) {
            game_input.wish_move.x -= 1.0;
        }
        if gp.button(Button::DPadRight) {
            game_input.wish_move.x += 1.0;
        }
    }

    let Some(&player) = my_players.players.get(&0) else {return};
    let mut out = HashMap::new();
    out.insert(player, game_input);

    client.client.send_message(
        DefaultChannel::Unreliable,
        ToServerMessage::PlayerGameInput(out).serialize()
    );
    
}