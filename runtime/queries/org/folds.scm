; Fold ranges for org.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block)
  (body)
  (dynamic_block)
  (list)
  (section)
  (table)
  (tag_list)
] @fold
