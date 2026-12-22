@tool
extends VBoxContainer

@onready var _title: Label = $NodeName
@onready var _editors: GridContainer = $Editor
@onready var _graph = %GraphEdit

var _selection: Array[GraphNode] = []


func _ready() -> void:
	_graph.node_selected.connect(_on_node_selected)
	_graph.node_deselected.connect(_on_node_removed)
	# Deleted or rebuilt nodes don't emit node_deselected.
	_graph.child_exiting_tree.connect(_on_node_removed)


func _on_node_selected(node: Node) -> void:
	if node is GraphNode and node not in _selection:
		_selection.append(node)
		_update()


func _on_node_removed(node: Node) -> void:
	if node in _selection:
		_selection.erase(node)
		_update()


func _update() -> void:
	_clear_editors()

	match _selection.size():
		0:
			_title.text = "None"
		1:
			_title.text = _selection[0].title
			_show_parameters(_selection[0])
		_:
			_title.text = "Multiple nodes selected"


func _clear_editors() -> void:
	for child in _editors.get_children():
		_editors.remove_child(child)
		child.queue_free()


func _show_parameters(node: GraphNode) -> void:
	var id: String = node.get_meta("nodeid")
	if id in [_graph.IMPORT_ID, _graph.EXPOSE_ID]:
		return # Special nodes have no parameters.

	var descriptor = YAPGServer.find_node(id)
	if descriptor == null:
		EditorInterface.get_editor_toaster().push_toast(
			"Unknown pipeline node type \"%s\"" % id,
			EditorToaster.SEVERITY_ERROR)
		return

	for param in descriptor.parameters:
		var editor := _make_editor(param, node)
		if editor:
			editor.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			_editors.add_child(editor)


## Returns null for unsupported parameter types.
func _make_editor(param: ParameterDescriptor, node: GraphNode) -> Control:
	var value: Variant = _graph.get_parameter(node, param.name)
	var save := func(v: Variant) -> void: _graph.set_parameter(node, param.name, v)

	match param.t:
		"Int":
			return _make_number(param.name, value, true, save)
		"Float":
			return _make_number(param.name, value, false, save)
		"Text":
			return _make_text(param.name, value, save)
		"Bool":
			return _make_bool(param.name, value, save)

	push_warning("Unsupported parameter type '%s'" % param.t)
	return null


func _make_number(label: String, value: Variant, integer: bool, save: Callable) -> EditorSpinSlider:
	var slider := EditorSpinSlider.new()
	slider.label = label
	slider.editing_integer = integer
	slider.step = 1.0 if integer else 0.001
	slider.allow_greater = true
	slider.allow_lesser = true
	if value != null:
		slider.value = value
	slider.value_changed.connect(
		func(v: float) -> void: save.call(int(v) if integer else v))
	return slider


func _make_text(label: String, value: Variant, save: Callable) -> LineEdit:
	var edit := LineEdit.new()
	edit.placeholder_text = label
	if value != null:
		edit.text = value
	edit.text_changed.connect(save)
	return edit


func _make_bool(label: String, value: Variant, save: Callable) -> CheckBox:
	var check := CheckBox.new()
	check.text = label
	if value != null:
		check.button_pressed = value
	check.toggled.connect(save)
	return check
