; Fold ranges for smithy.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (apply_statement)
  (apply_statement_block)
  (apply_statement_singular)
  (control_section)
  (control_statement)
  (enum_member)
  (enum_members)
  (enum_statement)
  (list_statement)
  (map_statement)
  (metadata_section)
  (metadata_statement)
  (namespace_statement)
  (node_array)
  (node_object)
  (node_object_key)
  (node_object_kvp)
  (operation_body)
  (operation_statement)
  (resource_statement)
  (service_statement)
  (set_statement)
  (shape_body)
  (shape_section)
  (shape_statement)
  (simple_shape_statement)
  (structure_statement)
  (trait_body)
  (trait_body_value)
  (trait_node_value)
  (trait_object_kvp)
  (trait_statement)
  (trait_structure)
  (union_statement)
  (use_statement)
] @fold
