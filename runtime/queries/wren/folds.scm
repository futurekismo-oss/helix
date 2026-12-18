; Fold ranges for wren.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (attribute)
  (call_body)
  (call_expression)
  (class_body)
  (class_definition)
  (conditional)
  (constructor)
  (for_statement)
  (getter_definition)
  (if_statement)
  (infix_operator_definition)
  (list)
  (map)
  (method_definition)
  (parameter_list)
  (prefix_operator_definition)
  (setter_definition)
  (static_getter_definition)
  (static_method_definition)
  (subscript_operator_definition)
  (subscript_setter_definition)
  (while_statement)
] @fold
