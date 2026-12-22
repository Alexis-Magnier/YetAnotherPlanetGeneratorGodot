@tool
extends Control

@onready var addPipeline:Control = $"AddPipeline"
@onready var addPipelineInstance:Control = $"AddPipelineInstance"

# probably worst solution, but works
func _process(_delta: float) -> void:
	_check(owner.selected)

func _check(instance: PipelineInstance) -> void:
	if instance == null:
		missing_instance()
		return
	
	if instance.pipeline == null:
		missing_pipeline()
		return
	
	hide()

func missing_instance() -> void:
	addPipeline.hide()
	addPipelineInstance.show()
	show()

func missing_pipeline() -> void:
	addPipeline.show()
	addPipelineInstance.hide()
	show()

func _on_pipeline_dock_new_selection(instance: PipelineInstance, _old: PipelineInstance) -> void:
	_check(instance)
