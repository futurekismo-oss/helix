; Fold ranges for elixir.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (anonymous_function)
  (body)
  (do_block)
  (list)
  (map)
  (stab_clause)
  (tuple)
] @fold
