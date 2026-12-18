; Fold ranges for move.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block)
  (expression_list)
  (field_initialize_list)
  (match_arm)
  (match_expression)
  (module_body)
  (named_fields)
  (spec_block)
] @fold
