use std::collections::HashMap;

use gamepads::{Button, GamepadId, Gamepads};
use macroquad::prelude::*;
use ecs::prelude::*;

#[macroquad::main("Controller Input")]
async fn main() {
    let mut app = SchedulerBuilder::new()
        .add_resource(GamepadsResource(Gamepads::new()))
        .add_system(poll_gamepads)
        .build_scheduler();
    
    let rect = Rect::new(0.0, 0.0, screen_width(), screen_height());
    let mut cam = Camera2D::from_display_rect(rect);
    cam.zoom = Vec2::new(1. / rect.w * 2., 1. / rect.h * 2.);
    set_camera(&cam);
    
    loop {
        clear_background(BLACK);


        // draw_circle(10.0, 10.0, 10.0, RED);

        app.run();

        next_frame().await;
    }
}



#[derive(Component)]
struct GamepadsResource(Gamepads);
#[derive(Component)]
struct GamepadToPlayerMap(HashMap<PlayerID, GamepadId>);
#[derive(Component)]
struct PlayerID;


fn poll_gamepads(mut gamepads: ResMut<GamepadsResource>){
    let gamepads = &mut gamepads.0;
    gamepads.poll();

    for gamepad in gamepads.all() {
        let stick = gamepad.left_stick();
        println!("id: {:?}", gamepad.id());
        println!("X: {}", stick.0);
        println!("Y: {}", stick.1);
        draw_circle(100.0*stick.0 + 100.0, -100.0*stick.1 + 100.0, 10.0, RED);

        let stick = gamepad.right_stick();
        println!("right x {}", stick.0);
        let a = gamepad.is_currently_pressed(Button::ActionRight);
        if a {println!("a is pressed")}
        draw_circle(100.0*stick.0 + 200.0, -100.0*stick.1 + 100.0, 10.0, RED);
    }
}

struct WorldSize(Vec2);
impl WorldSize{
}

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
    angle_velocity: f32,

    colliders: Box<[Collider]>,
}
enum Collider{
    Rectangle{
        width: f32,
        height: f32
    },
    Circle{
        radius: f32,
    }
}