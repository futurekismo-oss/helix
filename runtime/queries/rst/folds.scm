; Fold ranges for rst.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (block_quote)
  (body)
  (bullet_list)
  (definition)
  (definition_list)
  (enumerated_list)
  (field_body)
  (field_list)
  (line_block)
  (section)
  (substitution_definition)
] @fold
