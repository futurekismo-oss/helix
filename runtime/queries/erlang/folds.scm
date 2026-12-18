; Fold ranges for erlang.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (anonymous_function)
  (arguments)
  (bitstring)
  (block)
  (case)
  (clause)
  (function_clause)
  (if)
  (list)
  (map)
  (maybe)
  (receive)
  (try)
  (tuple)
] @fold
