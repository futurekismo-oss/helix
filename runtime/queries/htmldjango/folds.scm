; Fold ranges for htmldjango.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (branch_statement)
  (paired_statement)
  (unpaired_statement)
] @fold
