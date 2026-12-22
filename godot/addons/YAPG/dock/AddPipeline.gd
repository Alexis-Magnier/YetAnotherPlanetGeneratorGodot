@tool
extends Button

func _pressed() -> void:
	var pipeline = Pipeline.new()
	pipeline.resource_name = "New unamed pipeline"
	var selected:PipelineInstance = owner.selected
	selected.pipeline = pipeline
