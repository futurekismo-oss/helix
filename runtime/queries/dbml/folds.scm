; Fold ranges for dbml.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block)
  (definition)
  (enum)
  (enum_block)
  (index_block)
  (index_definition)
  (table)
] @fold
