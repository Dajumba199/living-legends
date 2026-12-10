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
	return execute_command(command_type, payload, -1, "")


func execute_command(
	command_type: String,
	payload: Dictionary = {},
	expected_revision: int = -1,
	explicit_command_id: String = ""
) -> Dictionary:
	var cmd_id: String = explicit_command_id
	if cmd_id.is_empty():
		_command_counter += 1
		cmd_id = "gd-%d" % _command_counter

	var req := {
		"protocol_version": PROTOCOL_VERSION,
		"command_id": cmd_id,
		"command_type": command_type,
		"payload": payload,
	}
	if expected_revision >= 0:
		req["expected_revision"] = expected_revision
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


func delete_save(save_id: String) -> Dictionary:
	return execute("session.delete_save", {"save_id": save_id})


func backup_db(backup_path: String) -> Dictionary:
	return execute("session.backup_db", {"path": backup_path})


func get_dashboard(save_id: String) -> Dictionary:
	return execute("snapshot.dashboard", {"save_id": save_id})


func advance_year(save_id: String, expected_revision: int = -1, cmd_id: String = "") -> Dictionary:
	return execute_command("turn.advance_year", {"save_id": save_id}, expected_revision, cmd_id)


func choose_option(
	save_id: String,
	choice_index: int,
	expected_revision: int = -1,
	cmd_id: String = ""
) -> Dictionary:
	return execute_command(
		"decision.choose",
		{"save_id": save_id, "choice_index": choice_index},
		expected_revision,
		cmd_id
	)


func shop_catalog(save_id: String) -> Dictionary:
	return execute("shop.catalog", {"save_id": save_id})


func buy_item(
	save_id: String,
	item_id: String,
	expected_revision: int = -1,
	cmd_id: String = ""
) -> Dictionary:
	return execute_command(
		"shop.buy",
		{"save_id": save_id, "item_id": item_id},
		expected_revision,
		cmd_id
	)


func succeed_life(save_id: String, expected_revision: int = -1, cmd_id: String = "") -> Dictionary:
	return execute_command("dynasty.succeed", {"save_id": save_id}, expected_revision, cmd_id)
