; Fold ranges for twig.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (array)
  (arrow_function)
  (assignment_statement)
  (for_statement)
  (from_statement)
  (function_identifier)
  (if_statement)
  (import_statement)
  (macro_statement)
  (parameters)
  (statement_directive)
  (tag_statement)
] @fold
