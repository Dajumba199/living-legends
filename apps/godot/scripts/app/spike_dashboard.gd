extends Control

@onready var _status_label: Label = %StatusLabel
@onready var _output_view: RichTextLabel = %OutputView
@onready var _open_button: Button = %OpenDbButton
@onready var _create_button: Button = %CreateLifeButton
@onready var _reload_button: Button = %ReloadButton
@onready var _close_button: Button = %CloseDbButton

var _current_save_id: String = ""


func _ready() -> void:
	_open_button.pressed.connect(_on_open_db_pressed)
	_create_button.pressed.connect(_on_create_life_pressed)
	_reload_button.pressed.connect(_on_reload_pressed)
	_close_button.pressed.connect(_on_close_db_pressed)
	_refresh_ping()


func _disposable_db_path() -> String:
	return ProjectSettings.globalize_path("user://phase1_spike_disposable.db")


func _refresh_ping() -> void:
	var res: Dictionary = SimulationBridge.ping()
	if res.get("status", "") == "ok":
		var data: Dictionary = res.get("data", {})
		_status_label.text = "Native Bridge OK — %s v%s (proto v%s, save v%s)" % [
			str(data.get("engine", "unknown")),
			str(data.get("crate_version", "?")),
			str(data.get("protocol_version", "?")),
			str(data.get("save_version", "?")),
		]
	else:
		_status_label.text = "Bridge Error: %s" % str(res.get("error_code", "UNKNOWN"))
	_render_json(res)


func _on_open_db_pressed() -> void:
	var res: Dictionary = SimulationBridge.open_db(_disposable_db_path())
	_render_json(res)


func _on_create_life_pressed() -> void:
	var res: Dictionary = SimulationBridge.create_life("Aria", "Human", 42)
	if res.get("status", "") == "ok":
		var data: Dictionary = res.get("data", {})
		_current_save_id = str(data.get("save_id", ""))
	_render_json(res)


func _on_reload_pressed() -> void:
	if _current_save_id.is_empty():
		var list_res: Dictionary = SimulationBridge.list_saves()
		_render_json(list_res)
		return
	var res: Dictionary = SimulationBridge.get_dashboard(_current_save_id)
	_render_json(res)


func _on_close_db_pressed() -> void:
	var res: Dictionary = SimulationBridge.close_db()
	_render_json(res)


func _render_json(payload: Dictionary) -> void:
	_output_view.text = JSON.stringify(payload, "  ")
