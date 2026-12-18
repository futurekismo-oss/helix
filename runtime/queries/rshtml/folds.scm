; Fold ranges for rshtml.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (as_clause)
  (component_tag_body)
  (else_clause)
  (for_stmt)
  (if_stmt)
  (rust_block)
  (template_params)
  (while_stmt)
] @fold
