@tool
extends Button

func _selected(path: String):
	if path.is_empty():
		return
	
	var pipeline:Pipeline = load(path)
	var selected:PipelineInstance = owner.selected
	selected.pipeline = pipeline

func _pressed() -> void:
	EditorInterface.popup_quick_open(_selected, [&"Pipeline"])
