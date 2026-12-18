; Fold ranges for prisma.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (array)
  (block_attribute_declaration)
  (column_declaration)
  (datasource_declaration)
  (enum_block)
  (enum_declaration)
  (formal_parameters)
  (generator_declaration)
  (model_declaration)
  (statement_block)
  (type_declaration)
  (view_declaration)
] @fold
