extends Control

@onready var _save_selector: OptionButton = %SaveSelector
@onready var _new_life_toggle_btn: Button = %NewLifeToggleButton
@onready var _backup_btn: Button = %BackupButton
@onready var _reload_btn: Button = %ReloadButton
@onready var _bridge_status_label: Label = %BridgeStatusLabel

@onready var _new_life_panel: PanelContainer = %NewLifePanel
@onready var _name_input: LineEdit = %NameInput
@onready var _species_input: LineEdit = %SpeciesInput
@onready var _seed_input: LineEdit = %SeedInput
@onready var _create_life_btn: Button = %CreateLifeButton
@onready var _cancel_new_life_btn: Button = %CancelNewLifeButton

@onready var _feedback_label: Label = %FeedbackLabel

@onready var _char_header_label: Label = %CharHeaderLabel
@onready var _char_stats_label: Label = %CharStatsLabel
@onready var _char_details_label: Label = %CharDetailsLabel

@onready var _advance_year_btn: Button = %AdvanceYearButton
@onready var _market_toggle_btn: Button = %MarketToggleButton
@onready var _succeed_btn: Button = %SucceedButton

@onready var _decision_panel: PanelContainer = %DecisionPanel
@onready var _event_title_label: Label = %EventTitleLabel
@onready var _event_text_label: Label = %EventTextLabel
@onready var _choices_box: VBoxContainer = %ChoicesBox

@onready var _market_panel: PanelContainer = %MarketPanel
@onready var _market_list: VBoxContainer = %MarketList

@onready var _chronicle_list: VBoxContainer = %ChronicleList

var _save_ids: Array[String] = []
var _current_save_id: String = ""
var _current_revision: int = -1
var _current_dashboard: Dictionary = {}
var _market_visible: bool = false


func _ready() -> void:
	_new_life_toggle_btn.pressed.connect(_on_new_life_toggle)
	_cancel_new_life_btn.pressed.connect(func() -> void: _new_life_panel.visible = false)
	_create_life_btn.pressed.connect(_on_create_life_pressed)
	_backup_btn.pressed.connect(_on_backup_pressed)
	_reload_btn.pressed.connect(_on_reload_pressed)
	_save_selector.item_selected.connect(_on_save_selected)
	_advance_year_btn.pressed.connect(_on_advance_year_pressed)
	_market_toggle_btn.pressed.connect(_on_market_toggle_pressed)
	_succeed_btn.pressed.connect(_on_succeed_pressed)

	_new_life_panel.visible = false
	_market_panel.visible = false
	_decision_panel.visible = false

	_bootstrap_session()


func _db_path() -> String:
	return ProjectSettings.globalize_path("user://living_legends_phase2.db")


func _bootstrap_session() -> void:
	var ping_res: Dictionary = SimulationBridge.ping()
	if ping_res.get("status", "") != "ok":
		_bridge_status_label.text = "Bridge unavailable: %s" % str(ping_res.get("error_code", "ERR"))
		_set_feedback("Native Rust bridge is not loaded.", true)
		return

	var open_res: Dictionary = SimulationBridge.open_db(_db_path())
	if open_res.get("status", "") != "ok":
		_set_feedback("Failed to open DB: %s" % str(open_res.get("error_message", "")), true)
		return

	_refresh_save_list(true)


func _refresh_save_list(select_first_if_empty: bool) -> void:
	var res: Dictionary = SimulationBridge.list_saves()
	if res.get("status", "") != "ok":
		_set_feedback(str(res.get("error_message", "Failed to list saves")), true)
		return

	var data: Dictionary = res.get("data", {})
	var saves: Array = data.get("saves", [])
	_save_ids.clear()
	_save_selector.clear()

	for entry_var: Variant in saves:
		var entry: Dictionary = entry_var as Dictionary
		var sid: String = str(entry.get("id", ""))
		var label: String = "%s (Age %d, Y%d)" % [
			str(entry.get("name", "Save")),
			int(entry.get("age_years", 0)),
			int(entry.get("year", 0)),
		]
		_save_ids.append(sid)
		_save_selector.add_item(label)

	if _save_ids.is_empty():
		_current_save_id = ""
		_current_revision = -1
		_current_dashboard = {}
		_new_life_panel.visible = true
		_render_empty_state()
		return

	var idx: int = _save_ids.find(_current_save_id)
	if idx < 0 and select_first_if_empty:
		idx = 0
	if idx >= 0:
		_save_selector.select(idx)
		_current_save_id = _save_ids[idx]
		_load_current_dashboard()


func _load_current_dashboard() -> void:
	if _current_save_id.is_empty():
		return
	var res: Dictionary = SimulationBridge.get_dashboard(_current_save_id)
	if res.get("status", "") != "ok":
		_set_feedback(str(res.get("error_message", "Failed to load dashboard")), true)
		return
	_apply_dashboard(res.get("data", {}) as Dictionary)


func _apply_dashboard(dash: Dictionary) -> void:
	_current_dashboard = dash
	_current_revision = int(dash.get("revision", 1))
	_bridge_status_label.text = "Rust Bridge OK | rev %d" % _current_revision
	var sel_idx: int = _save_ids.find(_current_save_id)
	if sel_idx >= 0:
		_save_selector.set_item_text(sel_idx, "%s (Age %d, Y%d)" % [
			str(dash.get("save_name", "Save")),
			int(dash.get("age_years", 0)),
			int(dash.get("year", 0)),
		])

	var alive: bool = bool(dash.get("is_alive", false))
	var state_tag: String = "Alive" if alive else "Deceased"
	var prof_val: Variant = dash.get("profession", null)
	var prof_str: String = str(prof_val) if prof_val != null else "Unemployed"
	_char_header_label.text = "%s (%s) — %s" % [
		str(dash.get("character_name", "")),
		str(dash.get("species", "")),
		state_tag,
	]
	_char_stats_label.text = "Age: %d  |  Year %d · M%d D%d  |  Health: %d  |  Gold: %d  |  Profession: %s" % [
		int(dash.get("age_years", 0)),
		int(dash.get("year", 0)),
		int(dash.get("month", 1)),
		int(dash.get("day", 1)),
		int(dash.get("health", 0)),
		int(dash.get("gold", 0)),
		prof_str,
	]

	var spouse_val: Variant = dash.get("spouse", null)
	var spouse_str: String = str(spouse_val) if spouse_val != null else "None"
	var children_arr: Array = dash.get("children", [])
	var traits_arr: Array = dash.get("traits", [])
	var traits_str: String = ", ".join(traits_arr) if not traits_arr.is_empty() else "None"
	var skills_dict: Dictionary = dash.get("skills", {})
	var skills_parts: Array[String] = []
	for k: Variant in skills_dict.keys():
		skills_parts.append("%s: %d" % [str(k), int(skills_dict[k])])
	var skills_str: String = ", ".join(skills_parts) if not skills_parts.is_empty() else "None"
	var inv_arr: Array = dash.get("inventory", [])
	var inv_parts: Array[String] = []
	for item_var: Variant in inv_arr:
		var item: Dictionary = item_var as Dictionary
		inv_parts.append("%s x%d" % [str(item.get("name", "")), int(item.get("quantity", 1))])
	var inv_str: String = ", ".join(inv_parts) if not inv_parts.is_empty() else "Empty"

	_char_details_label.text = "Spouse: %s  |  Heirs: %d\nTraits: %s\nSkills: %s\nInventory: %s" % [
		spouse_str,
		children_arr.size(),
		traits_str,
		skills_str,
		inv_str,
	]

	var pending_var: Variant = dash.get("pending_event", null)
	var has_pending: bool = typeof(pending_var) == TYPE_DICTIONARY
	_advance_year_btn.disabled = (not alive) or has_pending
	_market_toggle_btn.disabled = not alive
	_succeed_btn.visible = (not alive) and (not children_arr.is_empty())

	_render_pending_decision(pending_var)
	_render_chronicle(dash.get("chronicle", []) as Array)
	if _market_visible:
		_refresh_market()


func _render_empty_state() -> void:
	_bridge_status_label.text = "Rust Bridge OK | No save loaded"
	_char_header_label.text = "No Active Life"
	_char_stats_label.text = "Create a new character to begin."
	_char_details_label.text = ""
	_advance_year_btn.disabled = true
	_market_toggle_btn.disabled = true
	_succeed_btn.visible = false
	_decision_panel.visible = false
	_clear_container(_chronicle_list)


func _render_pending_decision(pending_var: Variant) -> void:
	_clear_container(_choices_box)
	if typeof(pending_var) != TYPE_DICTIONARY:
		_decision_panel.visible = false
		return

	var ev: Dictionary = pending_var as Dictionary
	_decision_panel.visible = true
	_event_title_label.text = str(ev.get("title", "Decision"))
	_event_text_label.text = str(ev.get("text", ""))

	var choices: Array = ev.get("choices", [])
	for c_var: Variant in choices:
		var c: Dictionary = c_var as Dictionary
		var idx: int = int(c.get("index", 0))
		var g_delta: int = int(c.get("gold_delta", 0))
		var h_delta: int = int(c.get("health_delta", 0))
		var affordable: bool = bool(c.get("affordable", true))
		var btn := Button.new()
		btn.custom_minimum_size = Vector2(0, 46)
		btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		btn.disabled = not affordable
		btn.text = "%s  (Gold %+d, Health %+d)%s" % [
			str(c.get("label", "Choose")),
			g_delta,
			h_delta,
			"" if affordable else " [Cannot afford]",
		]
		btn.pressed.connect(func() -> void: _on_choice_pressed(idx))
		_choices_box.add_child(btn)


func _render_chronicle(entries: Array) -> void:
	_clear_container(_chronicle_list)
	if entries.is_empty():
		var empty_lbl := Label.new()
		empty_lbl.text = "No chronicle entries yet."
		_chronicle_list.add_child(empty_lbl)
		return

	for e_var: Variant in entries:
		var e: Dictionary = e_var as Dictionary
		var lbl := Label.new()
		lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		lbl.text = "[Y%d M%d D%d] %s — %s" % [
			int(e.get("year", 0)),
			int(e.get("month", 1)),
			int(e.get("day", 1)),
			str(e.get("title", "")),
			str(e.get("description", "")),
		]
		_chronicle_list.add_child(lbl)


func _refresh_market() -> void:
	_clear_container(_market_list)
	if _current_save_id.is_empty():
		return
	var res: Dictionary = SimulationBridge.shop_catalog(_current_save_id)
	if res.get("status", "") != "ok":
		_set_feedback(str(res.get("error_message", "Failed to load market")), true)
		return

	var items: Array = res.get("data", {}).get("items", [])
	for item_var: Variant in items:
		var item: Dictionary = item_var as Dictionary
		var item_id: String = str(item.get("id", ""))
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 10)

		var lbl := Label.new()
		lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		lbl.text = "%s — %d gold (min age %d, HP %+d)%s" % [
			str(item.get("name", item_id)),
			int(item.get("price", 0)),
			int(item.get("min_age", 0)),
			int(item.get("health_delta", 0)),
			" [Owned]" if bool(item.get("owned", false)) else "",
		]
		row.add_child(lbl)

		var buy_btn := Button.new()
		buy_btn.custom_minimum_size = Vector2(96, 44)
		buy_btn.text = "Buy"
		buy_btn.disabled = not bool(item.get("affordable", false))
		buy_btn.pressed.connect(func() -> void: _on_buy_item_pressed(item_id))
		row.add_child(buy_btn)

		_market_list.add_child(row)


func _on_new_life_toggle() -> void:
	_new_life_panel.visible = not _new_life_panel.visible


func _on_create_life_pressed() -> void:
	var char_name: String = _name_input.text.strip_edges()
	var species: String = _species_input.text.strip_edges()
	var seed_text: String = _seed_input.text.strip_edges()
	var seed_val: int = -1
	if not seed_text.is_empty() and seed_text.is_valid_int():
		seed_val = int(seed_text)

	var res: Dictionary = SimulationBridge.create_life(char_name, species, seed_val)
	if res.get("status", "") != "ok":
		_set_feedback(str(res.get("error_message", "Failed to create life")), true)
		return

	var data: Dictionary = res.get("data", {})
	_current_save_id = str(data.get("save_id", ""))
	_new_life_panel.visible = false
	_set_feedback("Created new life: %s" % str(data.get("save_name", "")), false)
	_refresh_save_list(false)
	_apply_dashboard(data.get("dashboard", {}) as Dictionary)


func _on_save_selected(index: int) -> void:
	if index < 0 or index >= _save_ids.size():
		return
	_current_save_id = _save_ids[index]
	_load_current_dashboard()


func _on_reload_pressed() -> void:
	_refresh_save_list(true)
	_set_feedback("Reloaded from SQLite.", false)


func _on_backup_pressed() -> void:
	var backup_path: String = ProjectSettings.globalize_path("user://living_legends_phase2_backup.db")
	var res: Dictionary = SimulationBridge.backup_db(backup_path)
	if res.get("status", "") != "ok":
		_set_feedback(str(res.get("error_message", "Backup failed")), true)
		return
	_set_feedback("Backup saved to: %s" % str(res.get("data", {}).get("backup_path", backup_path)), false)


func _on_advance_year_pressed() -> void:
	if _current_save_id.is_empty():
		return
	var res: Dictionary = SimulationBridge.advance_year(_current_save_id, _current_revision)
	_handle_turn_result(res, "Advanced 1 year")


func _on_choice_pressed(choice_index: int) -> void:
	if _current_save_id.is_empty():
		return
	var res: Dictionary = SimulationBridge.choose_option(_current_save_id, choice_index, _current_revision)
	_handle_turn_result(res, "Decision resolved")


func _on_buy_item_pressed(item_id: String) -> void:
	if _current_save_id.is_empty():
		return
	var res: Dictionary = SimulationBridge.buy_item(_current_save_id, item_id, _current_revision)
	_handle_turn_result(res, "Purchased %s" % item_id)


func _on_succeed_pressed() -> void:
	if _current_save_id.is_empty():
		return
	var res: Dictionary = SimulationBridge.succeed_life(_current_save_id, _current_revision)
	if res.get("status", "") != "ok":
		_set_feedback(str(res.get("error_message", "Succession failed")), true)
		return
	var data: Dictionary = res.get("data", {})
	var heir_name: String = str(data.get("heir", {}).get("name", "Heir"))
	_set_feedback("Dynasty continues as %s!" % heir_name, false)
	_apply_dashboard(data.get("dashboard", {}) as Dictionary)
	_refresh_save_list(false)


func _on_market_toggle_pressed() -> void:
	_market_visible = not _market_visible
	_market_panel.visible = _market_visible
	if _market_visible:
		_refresh_market()


func _handle_turn_result(res: Dictionary, prefix: String) -> void:
	if res.get("status", "") != "ok":
		var code: String = str(res.get("error_code", "ERROR"))
		_set_feedback("[%s] %s" % [code, str(res.get("error_message", ""))], true)
		if code == "STALE_REVISION":
			_load_current_dashboard()
		return

	var data: Dictionary = res.get("data", {})
	var delta: Dictionary = data.get("delta", {})
	var us: int = int(res.get("diagnostics", {}).get("duration_microseconds", 0))
	_set_feedback(
		"%s (Age %d -> %d | HP %+d | Gold %+d | %d us)" % [
			prefix,
			int(delta.get("aged_from", 0)),
			int(delta.get("aged_to", 0)),
			int(delta.get("health_delta", 0)),
			int(delta.get("gold_delta", 0)),
			us,
		],
		false
	)
	_apply_dashboard(data.get("dashboard", {}) as Dictionary)


func _set_feedback(msg: String, is_error: bool) -> void:
	_feedback_label.text = msg
	_feedback_label.modulate = Color(1.0, 0.55, 0.55) if is_error else Color(0.75, 0.95, 0.8)


func _clear_container(container: Node) -> void:
	for child: Node in container.get_children():
		child.queue_free()
