; Fold ranges for typescript.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (array)
  (arrow_function)
  (call_expression)
  (class)
  (class_body)
  (class_declaration)
  (else_clause)
  (enum_declaration)
  (export_clause)
  (for_in_statement)
  (for_statement)
  (formal_parameters)
  (function_declaration)
  (function_expression)
  (generator_function_declaration)
  (if_statement)
  (interface_declaration)
  (member_expression)
  (method_definition)
  (named_imports)
  (object)
  (object_pattern)
  (object_type)
  (return_statement)
  (statement_block)
  (switch_case)
  (switch_default)
  (switch_statement)
  (template_substitution)
  (type_alias_declaration)
  (while_statement)
] @fold
