; Fold ranges for clojure.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (anon_fn_lit)
  (list_lit)
  (map_lit)
  (set_lit)
  (vec_lit)
] @fold
