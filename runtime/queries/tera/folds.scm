; Fold ranges for tera.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (array)
  (block_statement)
  (elif_clause)
  (else_clause)
  (extends_statement)
  (filter_statement)
  (for_statement)
  (if_statement)
  (import_statement)
  (include_statement)
  (macro_statement)
  (parameter_list)
  (raw_statement)
  (set_statement)
] @fold
