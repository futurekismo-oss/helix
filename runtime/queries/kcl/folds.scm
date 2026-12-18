; Fold ranges for kcl.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array_expr)
  (fn_definition)
  (if_expr)
  (non_fn_definition)
  (param_list)
  (variable_declaration)
] @fold
