; Fold ranges for wit.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (args)
  (enum_items)
  (fields)
  (flags)
  (resource_items)
  (union_items)
  (use_items)
  (variant_items)
  (variant_payload)
] @fold
