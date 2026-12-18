; Fold ranges for drools.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (accumulate_function)
  (annotation_array)
  (array_access)
  (array_literal)
  (block)
  (block_statements)
  (consequence_body)
  (entry_point_declaration)
  (enum_declaration)
  (for_init)
  (for_statement)
  (formal_parameters)
  (function_decl)
  (group_by_key_binding)
  (if_statement)
  (lhs_group_by)
  (modify_block)
  (object_creation)
  (parameters)
  (return_statement)
  (type_arguments)
  (type_declaration)
  (variable_declaration)
  (while_statement)
  (window_declaration)
] @fold
