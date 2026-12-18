; Fold ranges for r.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (braced_expression)
  (call)
  (function_definition)
  (parenthesized_expression)
] @fold
