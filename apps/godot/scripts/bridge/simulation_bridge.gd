extends Node

const PROTOCOL_VERSION: int = 1

var _native: Object = null
var _command_counter: int = 0


func _ready() -> void:
	_ensure_native()


func _ensure_native() -> bool:
	if _native != null:
		return true
	if ClassDB.class_exists(&"NativeSimulationBridge"):
		_native = ClassDB.instantiate(&"NativeSimulationBridge")
	return _native != null


func is_native_available() -> bool:
	return _ensure_native()


func execute(command_type: String, payload: Dictionary = {}) -> Dictionary:
	_command_counter += 1
	var req := {
		"protocol_version": PROTOCOL_VERSION,
		"command_id": "gd-%d" % _command_counter,
		"command_type": command_type,
		"payload": payload,
	}
	return execute_raw(JSON.stringify(req))


func execute_raw(raw_json: String) -> Dictionary:
	if not _ensure_native():
		return {
			"protocol_version": PROTOCOL_VERSION,
			"command_id": "",
			"status": "error",
			"error_code": "NATIVE_LIBRARY_UNAVAILABLE",
			"error_message": "NativeSimulationBridge GDExtension is not loaded. No GDScript simulation fallback is permitted.",
			"data": null,
			"diagnostics": {"duration_microseconds": 0},
		}

	var response_text: String = _native.call(&"execute_json", raw_json)
	var parsed: Variant = JSON.parse_string(response_text)
	if typeof(parsed) != TYPE_DICTIONARY:
		return {
			"protocol_version": PROTOCOL_VERSION,
			"command_id": "",
			"status": "error",
			"error_code": "BRIDGE_PARSE_ERROR",
			"error_message": "Failed to parse JSON response from native bridge.",
			"data": null,
			"diagnostics": {"duration_microseconds": 0},
		}
	return parsed as Dictionary


func ping() -> Dictionary:
	return execute("bridge.ping")


func open_db(db_path: String) -> Dictionary:
	return execute("session.open_db", {"path": db_path})


func close_db() -> Dictionary:
	return execute("session.close_db")


func list_saves() -> Dictionary:
	return execute("session.list_saves")


func create_life(character_name: String, species: String, seed: int = -1) -> Dictionary:
	var payload := {
		"name": character_name,
		"species": species,
	}
	if seed >= 0:
		payload["seed"] = seed
	return execute("session.create_life", payload)


func get_dashboard(save_id: String) -> Dictionary:
	return execute("snapshot.dashboard", {"save_id": save_id})
