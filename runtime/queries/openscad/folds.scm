; Fold ranges for openscad.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (assert_statement)
  (assign_block)
  (condition_update_clause)
  (for_block)
  (for_clause)
  (function_lit)
  (if_block)
  (if_clause)
  (include_statement)
  (intersection_for_block)
  (let_block)
  (list)
  (list_comprehension)
  (parameters)
  (union_block)
  (use_statement)
  (var_declaration)
] @fold
