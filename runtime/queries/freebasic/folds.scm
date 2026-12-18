; Fold ranges for freebasic.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (do_statement)
  (for_statement)
  (function_declaration)
  (if_statement)
  (sub_declaration)
  (while_statement)
] @fold
