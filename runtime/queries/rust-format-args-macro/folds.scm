; Fold ranges for rust-format-args-macro.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (array_expression)
  (attribute_item)
  (await_expression)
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
  (macro_definition)
  (match_block)
  (match_pattern)
  (parameters)
  (struct_item)
  (struct_pattern)
  (token_repetition)
  (token_tree)
  (token_tree_pattern)
  (trait_item)
  (tuple_expression)
  (tuple_pattern)
  (type_cast_expression)
  (union_item)
  (unit_expression)
  (use_list)
  (where_clause)
] @fold
