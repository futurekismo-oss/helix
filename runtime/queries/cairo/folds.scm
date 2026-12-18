; Fold ranges for cairo.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (array_expression)
  (block)
  (call_expression)
  (closure_expression)
  (declaration_list)
  (enum_item)
  (enum_variant_list)
  (field_declaration_list)
  (field_expression)
  (field_initializer_list)
  (function_item)
  (impl_item)
  (match_block)
  (match_pattern)
  (parameters)
  (struct_item)
  (struct_pattern)
  (token_tree)
  (trait_item)
  (tuple_expression)
  (tuple_pattern)
  (unit_expression)
  (use_list)
] @fold
