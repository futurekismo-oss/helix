; Fold ranges for lua-format-string.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (arguments)
  (assignment_statement)
  (block)
  (do_statement)
  (else_statement)
  (elseif_statement)
  (for_generic_clause)
  (for_numeric_clause)
  (for_statement)
  (function_declaration)
  (function_definition)
  (goto_statement)
  (if_statement)
  (implicit_variable_declaration)
  (label_statement)
  (method_index_expression)
  (parameters)
  (repeat_statement)
  (return_statement)
  (table_constructor)
  (variable_declaration)
  (variable_list)
  (while_statement)
] @fold
