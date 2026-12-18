; Fold ranges for gren.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (anonymous_function_expr)
  (as_clause)
  (exposing_list)
  (field_accessor_function_expr)
  (function_call_expr)
  (function_declaration_left)
  (if_else_expr)
  (import_clause)
  (infix_declaration)
  (list_expr)
  (list_pattern)
  (module_declaration)
  (operator_as_function_expr)
  (parenthesized_expr)
  (record_base_identifier)
  (record_expr)
  (record_pattern)
  (type_alias_declaration)
  (type_declaration)
  (upper_case_qid)
  (value_declaration)
] @fold
