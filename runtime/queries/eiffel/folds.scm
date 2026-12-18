; Fold ranges for eiffel.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (attribute_or_routine)
  (check)
  (class_declaration)
  (conditional)
  (conditional_expression)
  (converters)
  (creation_clause)
  (feature_adaptation)
  (feature_body)
  (feature_clause)
  (feature_declaration)
  (inheritance)
  (invariant)
  (iteration)
  (local_declarations)
  (loop)
  (multi_branch)
  (multi_branch_expression)
  (notes)
  (postcondition)
  (precondition)
  (quantifier_loop)
  (rescue)
] @fold
