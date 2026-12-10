//! Thin GDExtension adapter exposing `BridgeService` to Godot 4.7.
//!
//! Contains no gameplay rules: all simulation and persistence live in
//! `game-core` and `game-storage`.

pub mod protocol;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

use godot::classes::IRefCounted;
use godot::prelude::*;

use crate::protocol::{ping_request_json, BridgeService, PROTOCOL_VERSION};

struct LivingLegendsExtension;

#[gdextension]
unsafe impl ExtensionLibrary for LivingLegendsExtension {}

#[derive(GodotClass)]
#[class(base = RefCounted)]
pub struct NativeSimulationBridge {
    base: Base<RefCounted>,
    service: Mutex<BridgeService>,
}

#[godot_api]
impl IRefCounted for NativeSimulationBridge {
    fn init(base: Base<RefCounted>) -> Self {
        Self {
            base,
            service: Mutex::new(BridgeService::new()),
        }
    }
}

#[godot_api]
impl NativeSimulationBridge {
    #[func]
    fn execute_json(&self, request_json: GString) -> GString {
        let input = request_json.to_string();
        let result = catch_unwind(AssertUnwindSafe(|| match self.service.lock() {
            Ok(mut guard) => guard.execute_json(&input),
            Err(_) => internal_error_json("BRIDGE_MUTEX_POISONED", "Bridge state mutex poisoned."),
        }));

        match result {
            Ok(json) => GString::from(&json),
            Err(_) => GString::from(&internal_error_json(
                "NATIVE_PANIC",
                "Unexpected panic inside native simulation bridge.",
            )),
        }
    }

    #[func]
    fn ping(&self) -> GString {
        let req = ping_request_json("ping");
        self.execute_json(GString::from(&req))
    }
}

fn internal_error_json(code: &str, message: &str) -> String {
    format!(
        r#"{{"protocol_version":{},"command_id":"","status":"error","error_code":"{}","error_message":"{}","data":null,"diagnostics":{{"duration_microseconds":0}}}}"#,
        PROTOCOL_VERSION,
        code,
        message.replace('"', "'")
    )
}
