use std::time::Duration;

use ecs::prelude::*;
pub use vec2::*;
mod vec2;

struct PlayerID;
struct WorldSize(Vec2);



#[derive(Component)]
struct GameObject;
#[derive(Component)]
struct BulletObject;
#[derive(Component)]
struct PlayerObject;
#[derive(Component)]
struct Gravity{
    accel: f32
}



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

#[derive(Component)]
struct SimulationStepTimer(Timer);
impl SimulationStepTimer{
    fn new()->Self{
        Self(Timer::new(Duration::from_millis(100), true))
    }
    fn condition(timer: Res<SimulationStepTimer>)->bool{
        timer.0.just_finished()
    }
    fn tick(mut timer: ResMut<SimulationStepTimer>){
        timer.0.tick();
    }
}

pub struct SimulationPlugin;
impl Plugin for SimulationPlugin{
    fn add_plugin(self, builder: SchedulerBuilder)->SchedulerBuilder {
        builder
            .add_plugin(TimePlugin)
            .add_resource(SimulationStepTimer::new())
            .add_system(SimulationStepTimer::tick)
            
            .add_start_system(debug_setup)
            .add_conditional_system(SimulationStepTimer::condition, debug_rigidbodies)
            .add_conditional_system(SimulationStepTimer::condition, apply_gravity)
            .add_conditional_system(SimulationStepTimer::condition, move_rigidbodies)
            .add_plugin(FirstFramePlugin)
    }
}

fn debug_setup(mut commands: ResMut<Commands>){
    commands
        .new_entity()
        .add_component(Gravity{accel: -1.0})
        .add_component(RigidbodyObject{
            pos: Vec2::new(100.0, 100.0),
            vel: Vec2::new(0.0, 0.0),
            angle: 0.0,
            angle_vel: 1.0,
        })
        .add_component(GameObject);
}
fn debug_rigidbodies(bodies: Query<&RigidbodyObject>){
    for body in bodies{
        println!("pos: {:?}, vel: {:?}", body.pos, body.vel)
    }
}
fn move_rigidbodies(bodies: Query<&mut RigidbodyObject>){
    for mut body in bodies{
        let vel = body.vel;
        body.pos += vel;
        body.angle += body.angle_vel;
    }
}
fn apply_gravity(query: Query<(&mut RigidbodyObject, &Gravity)>){
    for (mut body, gravity) in query {
        body.vel.y += gravity.accel;
    }
}