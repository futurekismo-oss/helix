; Fold ranges for dhall.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block_comment)
  (expression)
  (forall_expression)
  (label_set)
  (lambda_expression)
  (list_literal)
  (record_literal)
  (record_literal_entry)
  (record_type_entry)
] @fold
