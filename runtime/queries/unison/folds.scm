; Fold ranges for unison.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (cases)
  (constructor)
  (delay_block)
  (exp_if)
  (kw_else)
  (kw_then)
  (pattern)
  (record)
  (term_declaration)
  (term_definition)
  (type_declaration)
  (type_signature)
] @fold
