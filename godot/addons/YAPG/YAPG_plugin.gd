@tool
extends EditorPlugin

var pipeline_dock:EditorDock = null

const DOCK_SCENE := "res://addons/YAPG/scenes/pipeline_dock.tscn"

func add_pipeline_dock():
	var scene: PackedScene = ResourceLoader.load(
		DOCK_SCENE, "", ResourceLoader.CACHE_MODE_REPLACE_DEEP)
	pipeline_dock = scene.instantiate()
	pipeline_dock.default_slot = EditorDock.DOCK_SLOT_BOTTOM
	pipeline_dock.reload.connect(reload_pipeline_dock)
	add_dock(pipeline_dock)

func remove_pipeline_dock():
	if pipeline_dock:
		remove_dock(pipeline_dock)
		pipeline_dock.queue_free()
		pipeline_dock = null

func reload_pipeline_dock():
	remove_pipeline_dock()
	add_pipeline_dock.call_deferred()

func _enter_tree() -> void:
	add_pipeline_dock()

func _exit_tree():
	remove_pipeline_dock()

func _has_main_screen():
	return false

func _make_visible(visible):
	pass


func _get_plugin_name():
	return "YAPG"

func _get_plugin_icon():
	return EditorInterface.get_editor_theme().get_icon("Node", "EditorIcons")
