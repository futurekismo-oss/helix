; Fold ranges for pkgbuild.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (case_item)
  (case_statement)
  (for_statement)
  (function_definition)
  (if_statement)
  (pipeline)
  (while_statement)
] @fold
