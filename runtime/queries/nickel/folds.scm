; Fold ranges for nickel.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (fun_expr)
  (ite_expr)
  (let_expr)
  (match_expr)
  (str_chunks_multi)
  (uni_record)
] @fold
