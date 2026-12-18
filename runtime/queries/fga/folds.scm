; Fold ranges for fga.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (condition_declaration)
  (contents)
  (relations)
  (type_declaration)
] @fold
