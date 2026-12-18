; Fold ranges for codeql.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (classlessPredicate)
  (dataclass)
  (datatype)
  (datatypeBranch)
  (memberPredicate)
] @fold
