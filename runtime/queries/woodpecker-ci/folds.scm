; Fold ranges for woodpecker-ci.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block_mapping)
  (block_mapping_pair)
  (block_node)
  (block_scalar)
  (block_sequence)
] @fold
