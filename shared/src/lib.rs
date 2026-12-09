use std::time::Duration;

use ecs::prelude::*;

pub use vec2::*;
pub use server_client_message::*;
use wincode::*;
mod vec2;
mod server_client_message;


#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
#[derive(SchemaWrite, SchemaRead)]
pub struct PlayerID(u32);
impl PlayerID {
    pub fn new(id: u32)->Self{
        Self(id)
    }
    pub fn id(&self)->u32{
        self.0
    }
}

#[derive(Debug, Clone, Copy)]
#[derive(SchemaRead, SchemaWrite)]
pub struct PlayerGameInput{
    pub wish_move: Vec2
}

// pub struct WorldSize(Vec2);



#[derive(Component)]
pub struct GameObject{
    pub netcode_id: NetcodeId
}
#[derive(Component)]
pub struct BulletObject;
#[derive(Component)]
pub struct PlayerObject{
    pub player: PlayerID
}
#[derive(Component)]
pub struct Gravity{
    pub accel: f32
}



#[derive(Component)]
pub struct Health{
    pub current: f32,
    pub max: f32
}

#[derive(Component, Debug, Clone)]
#[derive(SchemaWrite, SchemaRead)]
pub struct RigidbodyObject{
    pub pos: Vec2,
    pub vel: Vec2,
    pub angle: f32,
    pub angle_vel: f32,
}
#[derive(Component)]
pub enum Collider{
    Rectangle{
        width: f32,
        height: f32
    },
    Circle{
        radius: f32,
    }
}

#[derive(Component)]
pub struct SimulationStepTimer(Timer);
impl SimulationStepTimer{
    fn new()->Self{
        Self(Timer::new(Duration::from_millis(1000/30), true))
    }
    fn condition(timer: Res<SimulationStepTimer>)->bool{
        timer.0.just_finished()
    }
    fn tick(mut timer: ResMut<SimulationStepTimer>){
        timer.0.tick();
    }
}
pub trait SimulationStepTimerBuilder{
    fn add_simulation_tick_system<Input, S>(self, system: impl IntoSystem<Input, System = S>)->Self
        where S: SystemContainerTrait + 'static;
}
impl SimulationStepTimerBuilder for SchedulerBuilder{
    fn add_simulation_tick_system<Input, S>(self, system: impl IntoSystem<Input, System = S>)->Self
        where S: SystemContainerTrait + 'static
    {
        self.add_conditional_system(SimulationStepTimer::condition, system)
    }
}

pub struct SimulationPlugin;
impl Plugin for SimulationPlugin{
    fn add_plugin(self, builder: SchedulerBuilder)->SchedulerBuilder {
        builder
            .add_plugin(TimePlugin)
            .add_plugin(FrameCountPlugin)
            .add_resource(SimulationStepTimer::new())
            .add_system(SimulationStepTimer::tick)
            .add_resource(IdGenerator::new())
            
            // .add_simulation_tick_system(debug_rigidbodies)
            .add_simulation_tick_system(apply_gravity)
            .add_simulation_tick_system(move_rigidbodies)
    }
}


// fn debug_rigidbodies(bodies: Query<&RigidbodyObject>){
//     for body in bodies{
//         println!("pos: {:?}, vel: {:?}", body.pos, body.vel)
//     }
// }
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


#[derive(Component)]
pub struct IdGenerator{
    current: std::ops::RangeFrom<u32>,
}
impl IdGenerator{
    pub fn new()->Self{
        Self{current: 0..}
    }
    pub fn next(&mut self) -> u32 {
        self.current.next().unwrap()
    }
}