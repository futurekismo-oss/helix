; Fold ranges for graphql.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (arguments_definition)
  (definition)
  (directive_definition)
  (enum_type_definition)
  (enum_type_extension)
  (enum_value)
  (enum_value_definition)
  (enum_values_definition)
  (executable_definition)
  (field_definition)
  (fields_definition)
  (fragment_definition)
  (input_fields_definition)
  (input_object_type_definition)
  (input_object_type_extension)
  (input_value_definition)
  (interface_type_definition)
  (interface_type_extension)
  (list_value)
  (object_field)
  (object_type_definition)
  (object_type_extension)
  (object_value)
  (operation_definition)
  (root_operation_type_definition)
  (scalar_type_definition)
  (schema_definition)
  (selection_set)
  (type_definition)
  (type_system_definition)
  (union_type_definition)
  (variable_definition)
  (variable_definitions)
] @fold
