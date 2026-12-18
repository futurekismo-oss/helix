; Fold ranges for hare.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (array_literal)
  (binding_list)
  (case_options)
  (compound_expression)
  (constant_declaration)
  (declaration)
  (declarations)
  (enum_value)
  (enum_values)
  (for_loop)
  (for_predicate)
  (function_declaration)
  (global_declaration)
  (match_case)
  (member_list)
  (struct_field)
  (struct_fields)
  (struct_literal)
  (struct_union_field)
  (struct_union_fields)
  (switch_case)
  (switch_cases)
  (tuple_binding_name)
  (tuple_binding_names)
  (tuple_literal)
  (type_declaration)
] @fold
