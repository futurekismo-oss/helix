; Fold ranges for wesl.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (assignment_statement)
  (break_if_statement)
  (case_clause)
  (case_selector)
  (compound_statement)
  (const_assert_statement)
  (continuing_statement)
  (decrement_statement)
  (default_alone_clause)
  (else_clause)
  (else_if_clause)
  (for_statement)
  (func_call_statement)
  (function_decl)
  (if_clause)
  (if_statement)
  (import_collection)
  (increment_statement)
  (loop_statement)
  (param_list)
  (return_statement)
  (struct_body)
  (struct_decl)
  (struct_member)
  (switch_body)
  (switch_clause)
  (switch_statement)
  (template_list)
  (variable_or_value_statement)
  (while_statement)
] @fold
