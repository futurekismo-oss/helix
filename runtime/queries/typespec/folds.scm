; Fold ranges for typespec.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (decorator)
  (decorator_arguments)
  (decorator_declaration_statement)
  (enum_body)
  (enum_statement)
  (function_declaration_statement)
  (function_parameter_list)
  (interface_body)
  (interface_member)
  (interface_statement)
  (model_expression)
  (model_statement)
  (namespace_body)
  (operation_arguments)
  (operation_statement)
  (template_arguments)
  (template_parameters)
  (tuple_expression)
  (union_body)
  (union_statement)
] @fold
