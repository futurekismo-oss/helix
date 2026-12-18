; Fold ranges for qml.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arrow_function)
  (enum_body)
  (expression_statement)
  (function_declaration)
  (statement_block)
  (ui_object_definition)
  (ui_object_initializer)
] @fold
