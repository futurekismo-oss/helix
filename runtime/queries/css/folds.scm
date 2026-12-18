; Fold ranges for css.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block)
  (keyframe_block_list)
  (media_statement)
  (rule_set)
] @fold
