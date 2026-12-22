@tool
extends GraphEdit

## Editor view of a Pipeline. The Pipeline resource is the source of truth:
## each edit is written to it, and undo/redo restores it and rebuilds the view.
## Node parameters and import links belong to the selected PipelineInstance.

const ADD_NODE_ACTION := "YAPG_Pipeline_add_node"

# Special node ids
const IMPORT_ID := "@import"
const EXPOSE_ID := "@expose"

# Metadata keys
const NODE_ID := "nodeid"
const IMPORT_NAME := "import_name"      # import nodes
const EXPOSE_NAME := "expose_name"      # expose nodes
const NODE_UID := "uid"                  # all nodes, stable across edits
const INPUTS := "inputs"                # graph nodes
const OUTPUTS := "outputs"              # graph nodes
const SOURCE_BUTTON := "source_button"  # import graph nodes

const ANY_TYPE := 0

var _types: Dictionary = {}
var _nodes: Array[GraphNode] = []
var _pipeline: Pipeline
var _instance: PipelineInstance
var _next_id := 0
var _loading := false

@onready var _popup := %AddNodePopup


func _ready() -> void:
	_register_shortcut()
	connection_request.connect(_on_connection_request)
	disconnection_request.connect(_on_disconnection_request)
	delete_nodes_request.connect(_on_delete_nodes_request)
	end_node_move.connect(_on_node_move_ended)
	
	var undo_redo := EditorInterface.get_editor_undo_redo()
	undo_redo.history_changed.connect(_refresh_sources)
	undo_redo.version_changed.connect(_refresh_sources)


func _register_shortcut() -> void:
	if InputMap.has_action(ADD_NODE_ACTION):
		return
	InputMap.add_action(ADD_NODE_ACTION)
	var event := InputEventKey.new()
	event.keycode = KEY_A
	InputMap.action_add_event(ADD_NODE_ACTION, event)


# --- Public API --------------------------------------------------------------

## Use IMPORT_ID or EXPOSE_ID as `id` to add an import or expose node.
func add_node(id: String, at: Vector2 = Vector2.ZERO) -> void:
	_commit_change("Add pipeline node", _create_node.bind(id, at))


## Rebuilds the view from the pipeline.
func refresh() -> void:
	_loading = true
	_clear()
	if _pipeline:
		_load()
	_loading = false


## Returns null if the selected instance has not set this parameter.
func get_parameter(node: GraphNode, param_name: String) -> Variant:
	if _instance == null:
		return null
	return _instance.parameters.get(node.get_meta(NODE_UID), {}).get(param_name)


## Saved on the instance and undoable. Quick successive changes are merged.
func set_parameter(node: GraphNode, param_name: String, value: Variant) -> void:
	if _loading or _instance == null:
		return

	var uid: int = node.get_meta(NODE_UID)
	var before := _instance.parameters.duplicate(true)
	var after := before.duplicate(true)
	if not after.has(uid):
		after[uid] = {}
	after[uid][param_name] = value

	var undo_redo := EditorInterface.get_editor_undo_redo()
	undo_redo.create_action("Set %s of %s on %s" % [param_name, node.title, _instance.name],
			UndoRedo.MERGE_ENDS, _instance)
	undo_redo.add_do_property(_instance, "parameters", after)
	undo_redo.add_undo_property(_instance, "parameters", before)
	undo_redo.commit_action()


func to_graph_position(local_pos: Vector2) -> Vector2:
	return (local_pos + scroll_offset) / zoom


func _on_new_selection(instance: PipelineInstance, _old: PipelineInstance) -> void:
	_instance = instance
	_pipeline = instance.pipeline if instance else null
	refresh()


# --- Input and signals -------------------------------------------------------

func _unhandled_input(event: InputEvent) -> void:
	if visible and event.is_action_pressed(ADD_NODE_ACTION) and _is_mouse_over_empty_space():
		_popup.position = get_global_mouse_position()
		_popup.popup()
		get_viewport().set_input_as_handled()


func _is_mouse_over_empty_space() -> bool:
	var current: Node = get_viewport().gui_get_hovered_control()
	if current == null or (current != self and not is_ancestor_of(current)):
		return false
	while current != self:
		if current is GraphElement:
			return false
		current = current.get_parent()
	return true


func _on_connection_request(from: StringName, from_port: int, to: StringName, to_port: int) -> void:
	if is_node_connected(from, from_port, to, to_port):
		return
	if _can_connect(from, from_port, to, to_port):
		_commit_change("Connect node(s)", _connect_ports.bind(from, from_port, to, to_port))


## An empty type means "any" (expose inputs) or "not deduced yet" (import outputs).
func _can_connect(from: StringName, from_port: int, to: StringName, to_port: int) -> bool:
	var output: String = get_node(NodePath(from)).get_meta(OUTPUTS)[from_port]["type"]
	var input: String = get_node(NodePath(to)).get_meta(INPUTS)[to_port]["type"]
	return output.is_empty() or input.is_empty() or input == output


func _on_disconnection_request(from: StringName, from_port: int, to: StringName, to_port: int) -> void:
	_commit_change("Disconnect node(s)", disconnect_node.bind(from, from_port, to, to_port))


func _on_delete_nodes_request(names: Array[StringName]) -> void:
	var removable := names.filter(
		func (node_name: StringName) -> bool:
			return get_node_or_null(NodePath(node_name)) is GraphNode
	)

	if not removable.is_empty():
		_commit_change("Delete node(s)", _delete_nodes.bind(removable))


func _on_node_move_ended() -> void:
	_commit_change("Move node(s)")


# --- Edits and undo/redo -----------------------------------------------------

func _commit_change(action: String, change := Callable(),
		merge := UndoRedo.MERGE_DISABLE) -> void:
	if _loading or _pipeline == null:
		return

	var before := _snapshot()
	if change.is_valid():
		change.call()
		_update_import_types()
	_write_pipeline()

	var undo_redo := EditorInterface.get_editor_undo_redo()
	undo_redo.create_action(action, merge)
	undo_redo.add_do_method(self, "_restore", _pipeline, _snapshot())
	undo_redo.add_undo_method(self, "_restore", _pipeline, before)
	undo_redo.commit_action(false) # The change is already applied.


func _snapshot() -> Dictionary:
	return {
		"nodes": _pipeline.nodes.duplicate(),
		"connections": _pipeline.connections.duplicate(),
	}


func _restore(pipeline: Pipeline, snapshot: Dictionary) -> void:
	pipeline.nodes.assign(snapshot["nodes"])
	pipeline.connections.assign(snapshot["connections"])
	pipeline.emit_changed()
	if pipeline != _pipeline:
		return

	# Keep the selection across the rebuild.
	var selected := range(_nodes.size()).filter(func(i: int) -> bool: return _nodes[i].selected)
	refresh()
	for i in selected:
		if i < _nodes.size():
			_nodes[i].selected = true


func _create_node(id: String, at: Vector2) -> void:
	var description := NodeDescription.new()
	description.id = id
	if id == IMPORT_ID:
		description.set_meta(IMPORT_NAME, _unique_port_name(IMPORT_NAME, "port"))
	elif id == EXPOSE_ID:
		description.set_meta(EXPOSE_NAME, _unique_port_name(EXPOSE_NAME, "port"))

	var node := _build_node(description)
	if node:
		_add_to_graph(node)
		node.position_offset = (at - node.size / 2).snapped(Vector2.ONE * snapping_distance)


func _connect_ports(from: StringName, from_port: int, to: StringName, to_port: int) -> void:
	for c in get_connection_list():
		if c["to_node"] == to and c["to_port"] == to_port:
			disconnect_node(c["from_node"], c["from_port"], to, to_port)
	connect_node(from, from_port, to, to_port)


func _delete_nodes(names: Array) -> void:
	for c in get_connection_list():
		if c["from_node"] in names or c["to_node"] in names:
			disconnect_node(c["from_node"], c["from_port"], c["to_node"], c["to_port"])

	for node_name in names:
		var node := get_node(NodePath(node_name)) as GraphNode
		_nodes.erase(node)
		remove_child(node)
		node.queue_free()


# --- Building the view -------------------------------------------------------

func _clear() -> void:
	clear_connections()
	for node in _nodes:
		remove_child(node)
		node.queue_free()
	_nodes.clear()
	_next_id = 0


func _load() -> void:
	var by_index := {}

	for i in _pipeline.nodes.size():
		var node := _build_node(_pipeline.nodes[i])
		if node:
			_add_to_graph(node)
			by_index[i] = node

	for connection in _pipeline.connections:
		_load_connection(connection, by_index)


func _load_connection(connection: PipelineConnection, by_index: Dictionary) -> void:
	var from := by_index.get(connection.from_node) as GraphNode
	var to := by_index.get(connection.to_node) as GraphNode

	if from and to:
		var outputs: Array = from.get_meta(OUTPUTS)
		var inputs: Array = to.get_meta(INPUTS)
		if (connection.from_port < outputs.size() and connection.to_port < inputs.size()
				and _can_connect(from.name, connection.from_port, to.name, connection.to_port)):
			connect_node(from.name, connection.from_port, to.name, connection.to_port)
			# Deduce right away, so later connections are checked against this type.
			if from.get_meta(NODE_ID) == IMPORT_ID:
				_update_import_type(from)
			return

	push_warning("Dropped a connection that no longer matches the pipeline's ports.")


func _add_to_graph(node: GraphNode) -> void:
	node.name = "NODE_%d" % _next_id
	_next_id += 1
	_nodes.append(node)
	add_child(node)
	node.reset_size()


## Returns null if the node type is unknown.
func _build_node(description: NodeDescription) -> GraphNode:
	var node := GraphNode.new()
	var inputs: Array = []
	var outputs: Array = []

	match description.id:
		EXPOSE_ID:
			node.title = "Expose"
			var port_name: String = description.get_meta(EXPOSE_NAME, "port")
			node.set_meta(EXPOSE_NAME, port_name)
			inputs = [{"name": port_name, "type": ""}] # "" accepts any type.
		IMPORT_ID:
			node.title = "Import"
			var port_name: String = description.get_meta(IMPORT_NAME, "port")
			node.set_meta(IMPORT_NAME, port_name)
			outputs = [{"name": port_name, "type": ""}] # Deduced from connections.
		_:
			var descriptor = YAPGServer.find_node(description.id)
			if descriptor == null:
				push_warning("Unknown node type '%s'" % description.id)
				node.free()
				return null
			node.title = descriptor.name
			inputs = _to_ports(descriptor.inputs)
			outputs = _to_ports(descriptor.outputs)

	if not description.has_meta(NODE_UID):
		description.set_meta(NODE_UID, randi())
	node.set_meta(NODE_UID, description.get_meta(NODE_UID))
	node.set_meta(NODE_ID, description.id)
	node.set_meta(INPUTS, inputs)
	node.set_meta(OUTPUTS, outputs)
	node.position_offset = description.position

	for line in maxi(inputs.size(), outputs.size()):
		var row := HBoxContainer.new()
		if line < inputs.size():
			if description.id == EXPOSE_ID:
				row.add_child(_build_name_field(node, EXPOSE_NAME))
			else:
				row.add_child(_build_label(inputs[line]["name"], HORIZONTAL_ALIGNMENT_LEFT))
			node.set_slot_enabled_left(line, true)
			node.set_slot_type_left(line, _type_id(inputs[line]["type"]))
		if line < outputs.size():
			if description.id == IMPORT_ID:
				row.add_child(_build_name_field(node, IMPORT_NAME))
			else:
				row.add_child(_build_label(outputs[line]["name"], HORIZONTAL_ALIGNMENT_RIGHT))
			node.set_slot_enabled_right(line, true)
			node.set_slot_type_right(line, _type_id(outputs[line]["type"]))
		node.add_child(row)

	if description.id == IMPORT_ID:
		# A second row without ports, so the output stays in slot 0.
		var button := OptionButton.new()
		node.set_meta(SOURCE_BUTTON, button)
		button.get_popup().about_to_popup.connect(_fill_sources.bind(node, button))
		button.item_selected.connect(_on_source_selected.bind(node, button))
		node.add_child(button)
		_fill_sources(node, button)

	return node


func _build_label(text: String, alignment: HorizontalAlignment) -> Label:
	var label := Label.new()
	label.text = text
	label.horizontal_alignment = alignment
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return label


## `key` is IMPORT_NAME or EXPOSE_NAME.
func _build_name_field(node: GraphNode, key: String) -> LineEdit:
	var field := LineEdit.new()
	field.text = node.get_meta(key)
	field.custom_minimum_size.x = 120
	field.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	field.text_submitted.connect(func(_text: String) -> void: _rename_port(node, field, key))
	field.focus_exited.connect(func() -> void: _rename_port(node, field, key))
	return field


func _rename_port(node: GraphNode, field: LineEdit, key: String) -> void:
	if _loading:
		return
	var new_name := field.text.strip_edges()
	if new_name.is_empty() or new_name == node.get_meta(key):
		field.text = node.get_meta(key)
		return
	new_name = _unique_port_name(key, new_name)
	field.text = new_name
	_commit_change("Rename port", _set_port_name.bind(node, key, new_name))


func _set_port_name(node: GraphNode, key: String, port_name: String) -> void:
	node.set_meta(key, port_name)
	var ports: Array = node.get_meta(OUTPUTS if key == IMPORT_NAME else INPUTS)
	ports[0]["name"] = port_name


## Import names and expose names are unique independently of each other.
func _unique_port_name(key: String, base: String) -> String:
	var taken := _nodes.map(func(n: GraphNode) -> String: return n.get_meta(key, ""))
	var candidate := base
	var suffix := 2
	while candidate in taken:
		candidate = "%s_%d" % [base, suffix]
		suffix += 1
	return candidate


# --- Ports and types ---------------------------------------------------------

func _type_id(type_name: String) -> int:
	if type_name.is_empty():
		return ANY_TYPE
	if not _types.has(type_name):
		_types[type_name] = _types.size() + 1
		# Both directions: into expose nodes, and out of untyped import nodes.
		add_valid_connection_type(_types[type_name], ANY_TYPE)
		add_valid_connection_type(ANY_TYPE, _types[type_name])
	return _types[type_name]


func _to_ports(definitions: Array) -> Array:
	return definitions.map(func(d) -> Dictionary:
		return {"name": d.name, "type": String(d.type_name)})


func _update_import_types() -> void:
	for node in _nodes:
		if node.get_meta(NODE_ID) == IMPORT_ID:
			_update_import_type(node)


## An import takes the type of the typed inputs it feeds, if any.
func _update_import_type(node: GraphNode) -> void:
	var type := ""
	for c in get_connection_list():
		if c["from_node"] != node.name:
			continue
		var inputs: Array = get_node(NodePath(c["to_node"])).get_meta(INPUTS)
		type = inputs[c["to_port"]]["type"]
		if not type.is_empty():
			break

	node.get_meta(OUTPUTS)[0]["type"] = type
	node.set_slot_type_right(0, _type_id(type))
	_fill_sources(node, node.get_meta(SOURCE_BUTTON))


# --- Import links ------------------------------------------------------------

# A link is { "source": NodePath from the instance, "port": expose name }.

func _fill_sources(node: GraphNode, button: OptionButton) -> void:
	button.clear()
	button.add_item("<not linked>")
	button.disabled = _instance == null
	if _instance == null:
		return

	var link: Dictionary = _instance.imports.get(node.get_meta(NODE_UID), {})
	var wanted: String = node.get_meta(OUTPUTS)[0]["type"]
	var root := EditorInterface.get_edited_scene_root()
	var selected := 0 if link.is_empty() else -1

	for other in _scene_instances():
		if other.pipeline == null or _depends_on(other, _instance, []):
			continue
		for description in other.pipeline.nodes:
			if description.id != EXPOSE_ID:
				continue
			var port: String = description.get_meta(EXPOSE_NAME, "port")
			var type = _exposed_type(other, port, [])
			if type == null or not (wanted.is_empty() or type.is_empty() or type == wanted):
				continue
			var label := String(other.name if other == root else root.get_path_to(other))
			button.add_item("%s / %s" % [label, port])
			var index := button.item_count - 1
			button.set_item_metadata(index, {"source": _instance.get_path_to(other), "port": port})
			if _link_source(_instance, link) == other and link["port"] == port:
				selected = index

	if selected < 0:
		button.add_item("Invalid: %s / %s" % [link["source"], link["port"]])
		selected = button.item_count - 1
		button.set_item_metadata(selected, link)
		button.set_item_disabled(selected, true)
	button.select(selected)


func _refresh_sources() -> void:
	for node in _nodes:
		if node.get_meta(NODE_ID) == IMPORT_ID:
			_fill_sources(node, node.get_meta(SOURCE_BUTTON))


func _on_source_selected(index: int, node: GraphNode, button: OptionButton) -> void:
	if _loading or _instance == null:
		return

	var link = button.get_item_metadata(index) # null for "<not linked>"
	var uid: int = node.get_meta(NODE_UID)
	var before := _instance.imports.duplicate(true)
	var after := before.duplicate(true)
	if link == null:
		after.erase(uid)
	else:
		after[uid] = link
	if after == before:
		return

	var undo_redo := EditorInterface.get_editor_undo_redo()
	undo_redo.create_action("Link import %s" % node.get_meta(IMPORT_NAME),
			UndoRedo.MERGE_DISABLE, _instance)
	undo_redo.add_do_property(_instance, "imports", after)
	undo_redo.add_undo_property(_instance, "imports", before)
	undo_redo.commit_action()


func _scene_instances() -> Array:
	var root := EditorInterface.get_edited_scene_root()
	if root == null:
		return []
	var candidates: Array = [root] + root.find_children("*", "", true, false)
	return candidates.filter(func(n: Node) -> bool: return n is PipelineInstance)


## Returns null if the link is empty or its source is gone.
func _link_source(instance: PipelineInstance, link: Dictionary) -> PipelineInstance:
	if link.is_empty():
		return null
	return instance.get_node_or_null(link["source"]) as PipelineInstance


func _depends_on(instance: PipelineInstance, target: PipelineInstance, visited: Array) -> bool:
	if instance == target:
		return true
	if instance in visited or instance.pipeline == null:
		return false
	visited.append(instance)
	for description in instance.pipeline.nodes:
		if description.id != IMPORT_ID:
			continue
		var link: Dictionary = instance.imports.get(description.get_meta(NODE_UID, 0), {})
		var source := _link_source(instance, link)
		if source and _depends_on(source, target, visited):
			return true
	return false


## Type of an exposed port: "" if unknown, null if there is no connected port of that name.
func _exposed_type(instance: PipelineInstance, port_name: String, visited: Array) -> Variant:
	var pipeline: Pipeline = instance.pipeline
	if pipeline == null or instance in visited:
		return null
	for i in pipeline.nodes.size():
		var description: NodeDescription = pipeline.nodes[i]
		if description.id != EXPOSE_ID or description.get_meta(EXPOSE_NAME, "port") != port_name:
			continue
		for connection in pipeline.connections:
			if connection.to_node == i:
				return _output_type(instance, connection.from_node, connection.from_port,
						visited + [instance])
	return null


func _output_type(instance: PipelineInstance, index: int, port: int, visited: Array) -> String:
	var pipeline: Pipeline = instance.pipeline
	var description: NodeDescription = pipeline.nodes[index]
	if description.id != IMPORT_ID:
		var descriptor = YAPGServer.find_node(description.id)
		if descriptor == null or port >= descriptor.outputs.size():
			return ""
		return String(descriptor.outputs[port].type_name)

	for connection in pipeline.connections:
		if connection.from_node != index:
			continue
		var target = YAPGServer.find_node(pipeline.nodes[connection.to_node].id)
		if target and connection.to_port < target.inputs.size():
			return String(target.inputs[connection.to_port].type_name)

	var link: Dictionary = instance.imports.get(description.get_meta(NODE_UID, 0), {})
	var source := _link_source(instance, link)
	if source:
		var type = _exposed_type(source, link["port"], visited)
		if type != null:
			return type
	return ""


# --- Saving ------------------------------------------------------------------

func _write_pipeline() -> void:
	var indices := {}
	var descriptions: Array[NodeDescription] = []

	for i in _nodes.size():
		var node := _nodes[i]
		indices[node.name] = i

		var description := NodeDescription.new()
		description.id = node.get_meta(NODE_ID)
		description.position = node.position_offset
		for key in node.get_meta_list():
			if key == NODE_UID or key == IMPORT_NAME or key == EXPOSE_NAME:
				description.set_meta(key, node.get_meta(key))
		descriptions.append(description)

	var saved_connections: Array[PipelineConnection] = []
	for c in get_connection_list():
		var connection := PipelineConnection.new()
		connection.from_node = indices[c["from_node"]]
		connection.from_port = c["from_port"]
		connection.to_node = indices[c["to_node"]]
		connection.to_port = c["to_port"]
		saved_connections.append(connection)

	_pipeline.nodes.assign(descriptions)
	_pipeline.connections.assign(saved_connections)
	_pipeline.emit_changed()
