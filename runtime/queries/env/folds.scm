; Fold ranges for env.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array)
  (c_style_for_statement)
  (case_statement)
  (compound_statement)
  (declaration_command)
  (do_group)
  (elif_clause)
  (else_clause)
  (for_statement)
  (function_definition)
  (heredoc_body)
  (if_statement)
  (list)
  (redirected_statement)
  (while_statement)
] @fold
