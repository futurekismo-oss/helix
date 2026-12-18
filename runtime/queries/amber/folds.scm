; Fold ranges for amber.
;
; Derived from node types captured as indent scopes and
; function/class/block textobjects in this language's queries,
; plus block-like grammar node types where those were sparse.
; The editor only folds ranges spanning multiple lines.

[
  (array)
  (block)
  (command_modifier_block)
  (for_loop)
  (function_definition)
  (function_parameter_list)
  (handler_exited)
  (handler_failed)
  (handler_succeeded)
  (if_chain)
  (if_cond)
  (loop_infinite)
  (main_block)
  (parameter_list)
  (parentheses)
  (while_loop)
] @fold
