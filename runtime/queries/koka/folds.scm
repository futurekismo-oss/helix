; Fold ranges for koka.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (atom)
  (block)
  (constructor)
  (externdecl)
  (funbody)
  (handlerexpr)
  (matchexpr)
  (matchrule)
  (opclausex)
  (opexpr)
  (typedecl)
] @fold
