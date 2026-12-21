use godot::prelude::*;

#[allow(unused_imports, reason="Required for godot to find the custom nodes")]
use yapg_builtin::*;

mod server;
mod graph;
mod pipeline;
mod nodes;

pub use pipeline::*;

struct YAPG;

#[gdextension]
unsafe impl ExtensionLibrary for YAPG {
    fn min_level() -> InitLevel {
        InitLevel::Servers
    }

    fn on_stage_init(level: InitStage) {
        match level {
            InitStage::Servers => {
                server::register_server();
            }
            _ => (),
        }
    }

    fn on_stage_deinit(level: InitStage) {
        match level {
            InitStage::Servers => {
                server::unregister_server();
            }
            _ => (),
        }
    }
}