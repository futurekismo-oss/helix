; Fold ranges for fish.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (begin_statement)
  (for_statement)
  (function_definition)
  (if_statement)
  (switch_statement)
  (while_statement)
] @fold
