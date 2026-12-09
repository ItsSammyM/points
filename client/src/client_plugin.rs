use std::{net::{SocketAddr, UdpSocket}, time::SystemTime};

use ecs::prelude::*;
use rand::Rng as _;
use renet::{ConnectionConfig, DefaultChannel, RenetClient};
use renet_netcode::{ClientAuthentication, NetcodeClientTransport};
use shared::{SimulationStepTimerBuilder as _, ToClientMessage};

pub struct ClientPlugin;
impl Plugin for ClientPlugin{
    fn add_plugin(self, builder: SchedulerBuilder)->SchedulerBuilder {
        builder
            .add_resource(RenetClientStruct::new())
            .add_simulation_tick_system(client_netcode)
    }
}


#[derive(Component)]
pub struct RenetClientStruct{
    pub client: RenetClient,
    pub transport: NetcodeClientTransport,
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



fn client_netcode(mut net: ResMut<RenetClientStruct>, mut msgs: ResMut<Messages<ToClientMessage>>, dt: Res<DeltaTime>){
    let delta_time = dt.dt();
    let RenetClientStruct { ref mut client, ref mut transport } = *net;
    // Receive new messages and update client
    transport.update(delta_time, client).unwrap();
    client.update(delta_time);
    
    if client.is_connected() {
        // Receive message from server
        for channel in [DefaultChannel::ReliableOrdered, DefaultChannel::ReliableUnordered, DefaultChannel::Unreliable] {
            let channel: u8 = channel.into();
            while let Some(message) = client.receive_message(channel) {
                // Handle received message
                if let Result::Ok(message) = ToClientMessage::deserialize(message.to_vec()){
                    // println!("Server says: {:?}", message);
                    msgs.write(message);
                }else{
                    println!("Server says: {:?}", message);
                }
            }
        }
    }

    let _ = transport.send_packets(client);
}
