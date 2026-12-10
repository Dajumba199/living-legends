extends SceneTree


func _initialize() -> void:
	var ok := _run_all()
	quit(0 if ok else 1)


func _fail(reason: String) -> bool:
	printerr("PHASE1_SMOKE_FAIL: %s" % reason)
	return false


func _cleanup_db(base_path: String) -> void:
	for suffix: String in ["", "-wal", "-shm", "-journal"]:
		var p: String = base_path + suffix
		if FileAccess.file_exists(p):
			DirAccess.remove_absolute(p)


func _exec(bridge: Object, command_type: String, payload: Dictionary = {}) -> Dictionary:
	var req := {
		"protocol_version": 1,
		"command_id": "smoke-%s" % command_type,
		"command_type": command_type,
		"payload": payload,
	}
	var raw: String = bridge.call(&"execute_json", JSON.stringify(req))
	var parsed: Variant = JSON.parse_string(raw)
	if typeof(parsed) != TYPE_DICTIONARY:
		return {"status": "error", "error_code": "GDSCRIPT_PARSE_ERROR", "raw": raw}
	return parsed as Dictionary


func _run_all() -> bool:
	if not ClassDB.class_exists(&"NativeSimulationBridge"):
		return _fail("NativeSimulationBridge class not registered in ClassDB")

	var bridge: Object = ClassDB.instantiate(&"NativeSimulationBridge")
	if bridge == null:
		return _fail("Failed to instantiate NativeSimulationBridge")

	# 1. Ping
	var ping_res := _exec(bridge, "bridge.ping")
	if ping_res.get("status", "") != "ok":
		return _fail("bridge.ping failed: %s" % JSON.stringify(ping_res))
	var ping_data: Dictionary = ping_res.get("data", {})
	if int(ping_data.get("protocol_version", -1)) != 1:
		return _fail("Unexpected protocol_version in ping")
	if int(ping_data.get("save_version", -1)) != 1:
		return _fail("Unexpected save_version in ping")
	print("PING_OK duration_us=%s" % str(ping_res.get("diagnostics", {}).get("duration_microseconds", -1)))

	# 2. Malformed JSON
	var bad_json_raw: String = bridge.call(&"execute_json", "{bad")
	var bad_json: Variant = JSON.parse_string(bad_json_raw)
	if typeof(bad_json) != TYPE_DICTIONARY or (bad_json as Dictionary).get("error_code", "") != "INVALID_JSON":
		return _fail("Expected INVALID_JSON for malformed input, got: %s" % bad_json_raw)

	# 3. Unsupported protocol
	var bad_proto_raw: String = bridge.call(&"execute_json", JSON.stringify({
		"protocol_version": 99,
		"command_id": "bad-proto",
		"command_type": "bridge.ping",
		"payload": {},
	}))
	var bad_proto: Variant = JSON.parse_string(bad_proto_raw)
	if typeof(bad_proto) != TYPE_DICTIONARY or (bad_proto as Dictionary).get("error_code", "") != "UNSUPPORTED_PROTOCOL":
		return _fail("Expected UNSUPPORTED_PROTOCOL, got: %s" % bad_proto_raw)

	# 4. Unknown command
	var unknown_res := _exec(bridge, "unknown.cmd")
	if unknown_res.get("error_code", "") != "UNKNOWN_COMMAND":
		return _fail("Expected UNKNOWN_COMMAND, got: %s" % JSON.stringify(unknown_res))

	# 5. Disposable DB open -> create -> close -> reopen -> dashboard
	var db_path := ProjectSettings.globalize_path("user://phase1_headless_smoke.db")
	_cleanup_db(db_path)

	var open_res := _exec(bridge, "session.open_db", {"path": db_path})
	if open_res.get("status", "") != "ok":
		return _fail("session.open_db failed: %s" % JSON.stringify(open_res))
	print("OPEN_DB_OK duration_us=%s" % str(open_res.get("diagnostics", {}).get("duration_microseconds", -1)))

	var create_res := _exec(bridge, "session.create_life", {
		"name": "Aria",
		"species": "Human",
		"seed": 42,
	})
	if create_res.get("status", "") != "ok":
		return _fail("session.create_life failed: %s" % JSON.stringify(create_res))
	var create_data: Dictionary = create_res.get("data", {})
	var save_id: String = str(create_data.get("save_id", ""))
	if save_id.is_empty():
		return _fail("Empty save_id returned")
	var created_dash: Dictionary = create_data.get("dashboard", {})
	if created_dash.get("character_name", "") != "Aria" \
		or int(created_dash.get("age_years", -1)) != 0 \
		or int(created_dash.get("health", -1)) != 100 \
		or int(created_dash.get("gold", -1)) != 0 \
		or created_dash.get("is_alive", false) != true:
		return _fail("Unexpected created dashboard: %s" % JSON.stringify(created_dash))
	print("CREATE_LIFE_OK duration_us=%s" % str(create_res.get("diagnostics", {}).get("duration_microseconds", -1)))

	var close_res := _exec(bridge, "session.close_db")
	if close_res.get("status", "") != "ok":
		return _fail("session.close_db failed: %s" % JSON.stringify(close_res))

	# Reopen DB and verify persisted record
	var reopen_res := _exec(bridge, "session.open_db", {"path": db_path})
	if reopen_res.get("status", "") != "ok":
		return _fail("Reopen session.open_db failed: %s" % JSON.stringify(reopen_res))

	var dash_res := _exec(bridge, "snapshot.dashboard", {"save_id": save_id})
	if dash_res.get("status", "") != "ok":
		return _fail("snapshot.dashboard failed: %s" % JSON.stringify(dash_res))
	var dash_data: Dictionary = dash_res.get("data", {})
	if dash_data.get("character_name", "") != "Aria" \
		or dash_data.get("species", "") != "Human" \
		or int(dash_data.get("health", -1)) != 100 \
		or int(dash_data.get("year", -1)) != 0 \
		or int(dash_data.get("month", -1)) != 1 \
		or int(dash_data.get("day", -1)) != 1:
		return _fail("Persisted dashboard mismatch: %s" % JSON.stringify(dash_data))
	print("DASHBOARD_RELOAD_OK duration_us=%s" % str(dash_res.get("diagnostics", {}).get("duration_microseconds", -1)))

	_exec(bridge, "session.close_db")
	_cleanup_db(db_path)
	print("PHASE1_SMOKE_PASS")
	return true
