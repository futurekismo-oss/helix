; Fold ranges for make.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (define_directive)
  (else_directive)
  (list)
  (pattern_list)
  (rule)
  (shell_function)
] @fold
