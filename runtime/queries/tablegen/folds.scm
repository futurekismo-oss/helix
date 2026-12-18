; Fold ranges for tablegen.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (class)
  (foreach)
  (if)
  (multiclass)
  (multiclass_body)
  (multiclass_statement)
  (parent_class_list)
  (record_body)
  (statement)
  (statement_or_block)
] @fold
