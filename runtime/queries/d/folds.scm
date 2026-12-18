; Fold ranges for d.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (aggregate_body)
  (block_statement)
  (case_statement)
  (class_declaration)
  (expression_statement)
  (function_body)
  (function_declaration)
  (interface_declaration)
  (parameters)
  (scope_statement)
  (struct_declaration)
  (template_parameters)
] @fold
