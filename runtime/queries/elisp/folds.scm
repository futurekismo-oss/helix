; Fold ranges for elisp.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (function_definition)
  (hash_table)
  (list)
  (macro_definition)
] @fold
