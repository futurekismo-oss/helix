; Fold ranges for php.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (anonymous_class)
  (anonymous_function)
  (anonymous_function_use_clause)
  (arguments)
  (array_creation_expression)
  (arrow_function)
  (case_statement)
  (class_declaration)
  (compound_statement)
  (declaration_list)
  (default_statement)
  (enum_declaration)
  (expression_statement)
  (formal_parameters)
  (function_definition)
  (interface_declaration)
  (method_declaration)
  (property_hook)
  (property_hook_list)
  (return_statement)
  (switch_block)
  (trait_declaration)
] @fold
