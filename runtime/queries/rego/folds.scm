; Fold ranges for rego.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array)
  (array_compr)
  (module)
  (non_empty_set)
  (object)
  (object_compr)
  (rule_body)
  (set)
  (set_compr)
  (with_modifier)
] @fold
