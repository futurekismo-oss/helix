; Fold ranges for quint.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (constant_declaration)
  (if_else_condition)
  (import_segment_arguments)
  (list_access)
  (list_literal)
  (local_operator_definition)
  (match_case)
  (module_definition)
  (operator_definition)
  (record_literal)
  (tuple_literal)
  (typed_argument_list)
  (variable_definition)
] @fold
