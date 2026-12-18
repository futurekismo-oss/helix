; Fold ranges for common-lisp.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (accumulation_clause)
  (condition_clause)
  (do_clause)
  (for_clause)
  (list_lit)
  (loop_clause)
  (loop_macro)
  (map_lit)
  (repeat_clause)
  (set_lit)
  (termination_clause)
  (while_clause)
  (with_clause)
] @fold
