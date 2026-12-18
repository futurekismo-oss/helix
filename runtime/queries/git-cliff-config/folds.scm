; Fold ranges for git-cliff-config.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array)
  (inline_table)
  (table)
  (table_array_element)
] @fold
