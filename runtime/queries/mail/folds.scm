; Fold ranges for mail.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (atom_block)
  (body)
  (body_block)
  (quote_group)
  (quoted_block)
  (subject)
] @fold
