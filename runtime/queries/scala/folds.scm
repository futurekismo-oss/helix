; Fold ranges for scala.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (block)
  (class_definition)
  (colon_argument)
  (do_while_expression)
  (enum_case_definitions)
  (enum_definition)
  (for_expression)
  (function_definition)
  (import_declaration)
  (lambda_expression)
  (match_expression)
  (object_definition)
  (parameter)
  (trait_definition)
  (try_expression)
  (type_definition)
  (val_definition)
  (while_expression)
] @fold
