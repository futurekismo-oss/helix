; Fold ranges for go.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (block)
  (communication_case)
  (const_declaration)
  (default_case)
  (expression_case)
  (field_declaration_list)
  (func_literal)
  (function_declaration)
  (import_declaration)
  (keyed_element)
  (literal_element)
  (literal_value)
  (method_declaration)
  (method_elem)
  (parameter_list)
  (type_case)
  (type_declaration)
  (type_spec)
  (var_declaration)
] @fold
