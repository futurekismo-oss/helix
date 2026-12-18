; Fold ranges for elvish.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (braced_list)
  (catch)
  (else)
  (finally)
  (for)
  (function_definition)
  (if)
  (list)
  (map)
  (parameter_list)
  (try)
  (variable_declaration)
  (while)
] @fold
