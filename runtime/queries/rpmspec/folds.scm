; Fold ranges for rpmspec.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (elif_clause)
  (elifarch_clause)
  (elifos_clause)
  (else_clause)
  (if_statement)
  (ifarch_statement)
  (ifos_statement)
  (macro_definition)
  (shell_block)
  (with_operator)
] @fold
