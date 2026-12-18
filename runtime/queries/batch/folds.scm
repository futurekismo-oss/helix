; Fold ranges for batch.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (assignment_paren_group)
  (else_clause)
  (for_set)
  (for_set_group)
  (for_stmt)
  (if_stmt)
  (parenthesized)
] @fold
