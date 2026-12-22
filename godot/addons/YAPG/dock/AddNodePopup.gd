@tool
extends PopupMenu

const EXPOSE_ID := 999999999
const IMPORT_ID := 999999998

@onready var graph := %GraphEdit

var _node_ids: Array = []


func _ready() -> void:
	_build_menu()


func _build_menu() -> void:
	clear(true)
	_node_ids.clear()

	add_item("Expose", EXPOSE_ID)
	add_item("Import", IMPORT_ID)
	var submenus := _create_group_submenus()

	for node in YAPGServer.list_available_nodes():
		var menu: PopupMenu = submenus.get(node.group, self)
		menu.add_item(node.name, _node_ids.size())
		_node_ids.append(node.id)


func _create_group_submenus() -> Dictionary:
	var submenus := {}
	
	for group in YAPGServer.list_available_node_groups():
		var submenu := PopupMenu.new()
		submenu.name = group
		submenu.allow_search = true
		submenu.id_pressed.connect(_on_id_pressed)

		add_submenu_node_item(group, submenu)
		submenus[group] = submenu

	return submenus


func _on_id_pressed(id: int) -> void:
	var node_id:String
	
	match id:
		EXPOSE_ID: node_id = graph.EXPOSE_ID
		IMPORT_ID: node_id = graph.IMPORT_ID
		_: node_id = _node_ids[id]
	
	var graph_position: Vector2 = graph.to_graph_position(graph.get_local_mouse_position())
	graph.add_node(node_id, graph_position)
