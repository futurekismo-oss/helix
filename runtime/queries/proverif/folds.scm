; Fold ranges for proverif.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (clause)
  (clauses)
  (decl_table)
  (function_def)
  (function_macro_def)
  (process_foreach)
] @fold
