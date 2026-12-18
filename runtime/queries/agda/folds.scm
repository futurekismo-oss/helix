; Fold ranges for agda.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (do)
  (do_where)
  (function)
  (function_name)
  (lambda_clause)
  (lambda_clause_absurd)
  (module)
  (module_application)
  (module_assignment)
  (module_macro)
  (module_name)
  (record)
  (record_assignments)
  (record_constructor)
  (record_constructor_instance)
  (record_declarations_block)
  (record_name)
  (record_signature)
  (with_expressions)
] @fold
