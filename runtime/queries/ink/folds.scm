; Fold ranges for ink.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (choice_block)
  (cond_block)
  (gather_block)
  (knot_block)
  (list)
  (list_value_def)
  (list_value_defs)
  (list_values)
  (params)
  (stitch_block)
] @fold
