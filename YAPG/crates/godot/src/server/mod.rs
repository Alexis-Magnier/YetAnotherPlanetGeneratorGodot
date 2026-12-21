mod error;
mod server;

use godot::{classes::Engine, prelude::*};

use server::Server;

const SINGLETONE_NAME:&str = "YAPGServer";

pub fn register_server() {
    let server = Server::new_alloc();

    Engine::singleton().register_singleton(
        SINGLETONE_NAME,
        &server,
    );
}

pub fn unregister_server(){
    let mut engine = Engine::singleton();
    let name = StringName::from(SINGLETONE_NAME);
    
    if let Some(server) = engine.get_singleton(&name) {
        engine.unregister_singleton(&name);
        server.free();
    }
}