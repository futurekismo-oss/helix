; Fold ranges for pascal.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block)
  (case)
  (declSection)
  (declType)
  (defProc)
  (for)
  (foreach)
  (if)
  (interface)
  (repeat)
  (statement)
  (statements)
  (try)
  (while)
  (with)
] @fold
