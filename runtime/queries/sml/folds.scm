; Fold ranges for sml.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (case_exp)
  (do_dec)
  (list_exp)
  (list_pat)
  (record_exp)
  (record_pat)
  (record_ty)
  (struct_strexp)
  (tuple_exp)
  (tuple_pat)
  (tuple_ty)
] @fold
