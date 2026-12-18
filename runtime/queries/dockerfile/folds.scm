; Fold ranges for dockerfile.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (heredoc_block)
  (json_string_array)
] @fold
