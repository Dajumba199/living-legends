extends SceneTree


func _initialize() -> void:
	var ok := _run_all()
	quit(0 if ok else 1)


func _fail(reason: String) -> bool:
	printerr("PHASE2_SMOKE_FAIL: %s" % reason)
	return false


func _cleanup_db(base_path: String) -> void:
	for suffix: String in ["", "-wal", "-shm", "-journal"]:
		var p: String = base_path + suffix
		if FileAccess.file_exists(p):
			DirAccess.remove_absolute(p)


func _exec(
	bridge: Object,
	command_type: String,
	payload: Dictionary = {},
	expected_revision: int = -1,
	explicit_cmd_id: String = ""
) -> Dictionary:
	var cmd_id: String = explicit_cmd_id if not explicit_cmd_id.is_empty() else "p2-%s" % command_type
	var req := {
		"protocol_version": 1,
		"command_id": cmd_id,
		"command_type": command_type,
		"payload": payload,
	}
	if expected_revision >= 0:
		req["expected_revision"] = expected_revision
	var raw: String = bridge.call(&"execute_json", JSON.stringify(req))
	var parsed: Variant = JSON.parse_string(raw)
	if typeof(parsed) != TYPE_DICTIONARY:
		return {"status": "error", "error_code": "GDSCRIPT_PARSE_ERROR", "raw": raw}
	return parsed as Dictionary


func _run_all() -> bool:
	if not ClassDB.class_exists(&"NativeSimulationBridge"):
		return _fail("NativeSimulationBridge class not registered")

	var bridge: Object = ClassDB.instantiate(&"NativeSimulationBridge")
	if bridge == null:
		return _fail("Failed to instantiate NativeSimulationBridge")

	var db_path := ProjectSettings.globalize_path("user://phase2_parity_smoke.db")
	var backup_path := ProjectSettings.globalize_path("user://phase2_parity_smoke_backup.db")
	_cleanup_db(db_path)
	_cleanup_db(backup_path)

	var open_res := _exec(bridge, "session.open_db", {"path": db_path})
	if open_res.get("status", "") != "ok":
		return _fail("open_db failed: %s" % JSON.stringify(open_res))

	var create_res := _exec(bridge, "session.create_life", {
		"name": "Aria",
		"species": "Human",
		"seed": 42,
	})
	if create_res.get("status", "") != "ok":
		return _fail("create_life failed: %s" % JSON.stringify(create_res))

	var save_id: String = str(create_res.get("data", {}).get("save_id", ""))
	var rev: int = int(create_res.get("data", {}).get("revision", 1))

	# Advance until a pending decision appears (max 10 years)
	var pending_id: String = ""
	for step: int in range(10):
		var adv := _exec(
			bridge,
			"turn.advance_year",
			{"save_id": save_id},
			rev,
			"smoke-adv-%d" % step
		)
		if adv.get("status", "") != "ok":
			return _fail("advance_year failed: %s" % JSON.stringify(adv))
		rev = int(adv.get("data", {}).get("revision", rev))
		var dash: Dictionary = adv.get("data", {}).get("dashboard", {})
		var pid_var: Variant = dash.get("pending_event_id", null)
		if typeof(pid_var) == TYPE_STRING and not str(pid_var).is_empty():
			pending_id = str(pid_var)
			break

	if pending_id.is_empty():
		return _fail("No pending event appeared within 10 years")

	# Pending decision must block advance_year
	var blocked := _exec(bridge, "turn.advance_year", {"save_id": save_id}, rev, "smoke-blocked")
	if blocked.get("error_code", "") != "PENDING_DECISION_REQUIRED":
		return _fail("Expected PENDING_DECISION_REQUIRED, got: %s" % JSON.stringify(blocked))

	# Invalid choice index must return INVALID_CHOICE
	var bad_choice := _exec(
		bridge,
		"decision.choose",
		{"save_id": save_id, "choice_index": 99},
		rev,
		"smoke-bad-choice"
	)
	if bad_choice.get("error_code", "") != "INVALID_CHOICE":
		return _fail("Expected INVALID_CHOICE, got: %s" % JSON.stringify(bad_choice))

	# Stale revision must return STALE_REVISION
	var stale := _exec(
		bridge,
		"decision.choose",
		{"save_id": save_id, "choice_index": 0},
		9999,
		"smoke-stale"
	)
	if stale.get("error_code", "") != "STALE_REVISION":
		return _fail("Expected STALE_REVISION, got: %s" % JSON.stringify(stale))

	# Close and reopen DB: pending event must persist without reroll
	_exec(bridge, "session.close_db")
	_exec(bridge, "session.open_db", {"path": db_path})
	var reload_res := _exec(bridge, "snapshot.dashboard", {"save_id": save_id})
	if reload_res.get("status", "") != "ok":
		return _fail("reload snapshot.dashboard failed: %s" % JSON.stringify(reload_res))
	var reloaded_dash: Dictionary = reload_res.get("data", {})
	if str(reloaded_dash.get("pending_event_id", "")) != pending_id:
		return _fail("Pending event changed after reload")
	rev = int(reloaded_dash.get("revision", 1))

	# Resolve choice 0 with explicit command_id, then retry for idempotency
	var choose_res := _exec(
		bridge,
		"decision.choose",
		{"save_id": save_id, "choice_index": 0},
		rev,
		"smoke-choose-1"
	)
	if choose_res.get("status", "") != "ok":
		return _fail("decision.choose failed: %s" % JSON.stringify(choose_res))
	var post_choose_rev: int = int(choose_res.get("data", {}).get("revision", -1))
	var post_choose_dash: Dictionary = choose_res.get("data", {}).get("dashboard", {})
	if post_choose_dash.get("pending_event_id", null) != null:
		return _fail("Pending event should be cleared after choice")

	var retry_res := _exec(
		bridge,
		"decision.choose",
		{"save_id": save_id, "choice_index": 0},
		rev,
		"smoke-choose-1"
	)
	if retry_res.get("status", "") != "ok" or int(retry_res.get("data", {}).get("revision", -1)) != post_choose_rev:
		return _fail("Idempotent retry failed: %s" % JSON.stringify(retry_res))

	# Succeed while alive must be rejected
	var alive_succ := _exec(bridge, "dynasty.succeed", {"save_id": save_id}, post_choose_rev, "smoke-succ")
	if alive_succ.get("error_code", "") != "CHARACTER_STILL_ALIVE":
		return _fail("Expected CHARACTER_STILL_ALIVE, got: %s" % JSON.stringify(alive_succ))

	# Backup DB and verify restorable copy
	var bkp_res := _exec(bridge, "session.backup_db", {"path": backup_path})
	if bkp_res.get("status", "") != "ok":
		return _fail("session.backup_db failed: %s" % JSON.stringify(bkp_res))

	_exec(bridge, "session.close_db")
	var open_bkp := _exec(bridge, "session.open_db", {"path": backup_path})
	if open_bkp.get("status", "") != "ok":
		return _fail("open backup failed: %s" % JSON.stringify(open_bkp))

	var bkp_dash_res := _exec(bridge, "snapshot.dashboard", {"save_id": save_id})
	if bkp_dash_res.get("status", "") != "ok":
		return _fail("backup dashboard failed: %s" % JSON.stringify(bkp_dash_res))
	var bkp_dash: Dictionary = bkp_dash_res.get("data", {})
	if int(bkp_dash.get("age_years", -1)) != int(post_choose_dash.get("age_years", -2)) \
		or int(bkp_dash.get("event_log_len", -1)) != int(post_choose_dash.get("event_log_len", -2)):
		return _fail("Backup dashboard mismatch")

	_exec(bridge, "session.close_db")
	_cleanup_db(db_path)
	_cleanup_db(backup_path)
	print("PHASE2_SMOKE_PASS rev=%d age=%d log_len=%d" % [
		post_choose_rev,
		int(bkp_dash.get("age_years", 0)),
		int(bkp_dash.get("event_log_len", 0)),
	])
	return true
