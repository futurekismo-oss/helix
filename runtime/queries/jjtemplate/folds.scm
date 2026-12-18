; Fold ranges for jjtemplate.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (formal_parameters)
  (function)
  (function_arguments)
] @fold
