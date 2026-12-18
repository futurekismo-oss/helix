; Fold ranges for java.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (annotation_argument_list)
  (annotation_type_body)
  (argument_list)
  (array_initializer)
  (block)
  (class_body)
  (class_declaration)
  (constructor_body)
  (constructor_declaration)
  (element_value_array_initializer)
  (enum_body)
  (enum_declaration)
  (formal_parameters)
  (interface_body)
  (interface_declaration)
  (method_declaration)
  (module_body)
  (record_declaration)
  (switch_block)
  (switch_block_statement_group)
] @fold
