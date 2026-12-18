; Fold ranges for pug.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block_append)
  (block_definition)
  (block_prepend)
  (case)
  (else)
  (mixin_definition)
  (script_block)
  (while)
] @fold
