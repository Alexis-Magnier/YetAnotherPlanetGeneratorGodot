@tool
extends EditorDock


signal reload;
signal new_selection(instance: PipelineInstance, old: PipelineInstance)

var selected: PipelineInstance

func _ready() -> void:
	EditorInterface.get_selection().selection_changed.connect(_on_selection_changed)
	_on_selection_changed()

func _on_reload_pressed() -> void:
	reload.emit()

func _on_close_pressed() -> void:
	close()

func _on_selection_changed() -> void:
	var nodes := EditorInterface.get_selection().get_top_selected_nodes()
	if nodes.size() != 1:
		return

	var instance := nodes[0] as PipelineInstance
	if instance == null:
		return

	if instance != selected:
		set_selected(instance)
	make_visible()

func _selection_removed() -> void:
	set_selected(null)

func set_selected(node: PipelineInstance) -> void:
	if is_instance_valid(selected):
		selected.tree_exiting.disconnect(_selection_removed)
	
	var old = selected
	selected = node

	if selected:
		selected.tree_exiting.connect(_selection_removed)

	new_selection.emit(selected, old)
