; Fold ranges for cel.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (map_entry)
  (struct_expression)
  (struct_fields)
] @fold
