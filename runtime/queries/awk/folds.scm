; Fold ranges for awk.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array_ref)
  (block)
  (delete_statement)
  (do_while_statement)
  (else_clause)
  (exit_statement)
  (exp_list)
  (for_in_statement)
  (for_statement)
  (func_def)
  (if_statement)
  (param_list)
  (piped_io_statement)
  (print_statement)
  (printf_statement)
  (redirected_io_statement)
  (return_statement)
  (switch_body)
  (switch_case)
  (switch_default)
  (switch_statement)
  (while_statement)
] @fold
