; Fold ranges for v.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block)
  (const_declaration)
  (for_statement)
  (function_declaration)
  (function_literal)
  (if_expression)
  (match_expression)
  (struct_declaration)
  (struct_field_declaration)
  (unsafe_expression)
  (var_declaration)
] @fold
