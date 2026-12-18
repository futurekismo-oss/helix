; Fold ranges for ocaml.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (else_clause)
  (fun_expression)
  (function_expression)
  (let_binding)
  (match_case)
  (method_definition)
  (module_definition)
  (record_declaration)
  (signature)
  (structure)
  (then_clause)
  (type_binding)
  (type_definition)
  (value_definition)
] @fold
