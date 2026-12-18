; Fold ranges for hdl.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (builtin_body)
  (chip_body)
  (chip_definition)
  (clocked_body)
  (in_section)
  (out_section)
  (parts_body)
] @fold
