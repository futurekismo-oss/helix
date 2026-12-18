; Fold ranges for gdscript.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array)
  (body)
  (class_definition)
  (constructor_definition)
  (dictionary)
  (enum_definition)
  (for_statement)
  (function_definition)
  (if_statement)
  (lambda)
  (match_statement)
  (pattern_section)
  (setget)
  (while_statement)
] @fold
