; Fold ranges for circom.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (argument_list)
  (block_statement)
  (component_declaration_statement)
  (for_statement)
  (function_body)
  (function_definition)
  (if_statement)
  (main_component_definition)
  (parameter_list)
  (return_statement)
  (signal_declaration_statement)
  (template_body)
  (template_definition)
  (variable_declaration_statement)
  (while_statement)
] @fold
