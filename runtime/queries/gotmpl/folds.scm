; Fold ranges for gotmpl.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (block_action)
  (if_action)
  (range_variable_definition)
  (variable_definition)
  (with_action)
] @fold
