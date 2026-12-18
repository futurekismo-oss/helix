; Fold ranges for basic.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array_declaration)
  (data_statement)
  (dim_statement)
  (for_statement)
  (gosub_statement)
  (goto_statement)
  (if_statement)
  (input_statement)
  (let_statement)
  (line_number_statement)
  (next_statement)
  (print_statement)
  (read_statement)
  (rem_statement)
] @fold
