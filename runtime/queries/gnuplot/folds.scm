; Fold ranges for gnuplot.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array_definition)
  (do_clause)
  (function_definition)
  (loop)
  (parameter_list)
  (set_argument)
  (set_arguments)
  (set_command)
  (title_clause)
  (using_clause)
  (with_clause)
] @fold
